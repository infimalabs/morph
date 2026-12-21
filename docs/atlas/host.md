# Host cards

Mechanisms for a host that spends work: bills, deadlines, bands, standby, queues, limits, held-out judgment, stakes, trees and memory. The first two cards give an identity and a counterexample; the readiness replay checks concrete instances. Charts are defined on the [front page][charts].

[charts]: README.md#charts

An advisory is scored on the answer it gave at the moment, from what was known then. Agreement with what the host later did is not evidence, because the later action had other causes and other information; a schedule picked after the fact is a bound and never a contender.

## HOST-COST-1 — Work adds and prices read it

- **Arrow**: reading; forgets; aligns.
- **Information**: Forgets everything about a path except seven counts, and a bill keeps one number of those. Two records line up only on compatible endpoint state, instrument, clock and units, which is the aligns mark.
- **Status**: proved: bills add over joined records, and a change of units with reciprocal prices leaves the bill unchanged. finite outcome: in the recorded replay no candidate passed at either move price.
- **Plain**: Every tick maps to whole counts on seven axes: reads, tests, idle, warming and serving worker-minutes, waiting job-minutes and moves. Joining two stretches adds their counts. For a fixed list of nonnegative prices the bill is B(w) = Σ pᵢwᵢ, so B(v + w) = B(v) + B(w). Measuring an axis in units d times smaller multiplies its count by d and divides its price by d. In whole numbers that works only when both fit exactly: 7 waits at price 16 are 28 quarter-waits at price 4, and thirds of a wait would need a price of 16/3.
- **GA**: Chart E(7). Work is a grade-1 vector and the prices are a vector in the reciprocal basis; the bill is the scalar part of their product. A change of units rescales a basis vector and its reciprocal oppositely and changes neither vector nor the scalar. A passive change of units moves nothing physical.
- **Compose**: `Work::join` for adjacent stretches, then `Work::bill`. The fiber of a record is every path with the same seven counts (HOST-FLOOR-1). A bill is a sum because work adds, so averages of bills are arithmetic. Prices or times from different regimes are not mixed.
- **Witness**: `examples/atlas/host.rs` (`cost`) calls `readiness::Work::{join, bill}`: 48 reads, 7 waits and 3 moves at prices 1, 16 and 64 bill 352 in either unit. Refusal: a join past the word size returns `None`.
- **Evidence**: `docs/research/coordination/readiness.md#host-cost-1-additive-work-reciprocal-prices`; [HOST.ADV.M and HOST.ADV.G](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/advisory.md) (the same bill behind a suggestion that is displayed and never acted on); `src/experimental/readiness.rs`; `examples/readiness.rs`.

## HOST-FLOOR-1 — A bill cannot certify a deadline

- **Arrow**: projection; forgets.
- **Information**: Forgets which waits were long. A total of 7 hides whether two jobs or three waited more than one unit.
- **Status**: proved by a counterexample. It proves that no inverse exists; it does not rank policies.
- **Plain**: For first-come-first-served waits d, the number of waits above a deadline is not a function of Σd. Waits 1, 1, 2, 3 and waits 1, 2, 2, 2 have the same seven counts and the same bill, and two jobs miss a deadline of one unit in the first and three in the second.
- **GA**: Chart E(7). The two histories have the same grade-1 work vector, not merely the same bill at one price list, so every expression in that vector agrees on them. The arrow from the ledger to the count of misses does not exist.
- **Compose**: Keep the clock of each offer, or a separately counted number of misses, beside the bill. After this projection only questions that are functions of the seven counts can be answered.
- **Witness**: `examples/atlas/host.rs` (`floor`) calls `Work::bill` on both wait lists.
- **Evidence**: `docs/research/coordination/readiness.md#host-floor-1-why-a-bill-cannot-certify-a-deadline`; `src/experimental/readiness.rs`.
- **Related**: [Ready repairs under an editable calendar](https://github.com/infimalabs/morph/blob/HEAD/docs/research/coordination/readiness.md#how-much-can-the-next-repair-batch-promise) (checkout) keep exactly the future batch limits when slots are fixed, not the count of work already billed.

## HOST.BAND — Bands, step limits and reserve

- **Arrow**: ratio + projection; forgets; multi-scale.
- **Information**: Forgets the target beyond the step limit: from 10, targets 25 and 500 give the same first step. A hold band forgets small changes on purpose.
- **Status**: proved for the properties stated. finite outcome: in the replay, keeping one worker ready had the smallest worst excess over the oracle bound when a move cost sixteen worker-minutes and not when it cost one.
- **Plain**: Five bands come from the stations: a base size times r(q) for q from −2 to 2, so fifteen units give 7, 10, 15, 20 and 24. A hold band keeps the present size while the target stays within a width and otherwise takes the nearest feasible size. A step limit bounds one move. Limited by a ratio, at most doubling or halving, the way from 10 to 80 and the way back both take three steps; limited by a fixed amount, the way up and the way down differ in ratio. Reserve and step limit are separate: spare capacity avoids restarts and cannot cap a jump.
- **GA**: Chart H. A ratio-limited step is a boost whose parameter is at most ln 2 in size, and three of them compose to boost(ln 8). The clamp itself is a projection: many targets, one step.
- **Compose**: Steps compose as CORE.SCALE while the clamp is inactive. Bands come from CORE.CUBIC. Between two band edges that are ratios the midpoint is their geometric mean. A band is a choice of what to ignore, so it needs a stated cost of a wrong hold and of a wrong move (SENSE.VALUE).
- **Witness**: `examples/atlas/host.rs` (`band`) calls `CubicStep::scale` through `station_factor` and composes three doubling boosts.
- **Evidence**: `docs/research/coordination/readiness.md`; [HOST.MODE.M and HOST.MODE.G](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/mode.md) (model result no-go: five designed tapes cannot separate a hold band from a no-memory rule or a two-in-a-row latch); [CORE.CUBIC](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/cubic.md).

## HOST.STANDBY — When a spare pays

- **Arrow**: ratio; keeps.
- **Information**: Keeps. Changing the number of spares by a factor scales the holding cost up and the waiting cost down by that factor; the trade is one-to-one along a curve of constant product.
- **Status**: proved for this cost model: for h, w, s > 0, h·s + w/s is at least 2·√(h·w), with equality at s = √(w/h). In the fixed-oscillator replay, phase-based standby failed its held-out stress test and lost to an ordinary phase rival.
- **Plain**: Charge h per spare and assume the waiting bill is w/s for s spares. That inverse waiting term is a model input, not a queue law. The two terms have the same geometric mean √(h·w) for every positive s, and the least total is twice that mean, reached where the two terms are equal. With h = 4 and w = 36 the least cost is 24 at 3 spares and the geometric mean is 12. Staying warm at 3 a minute matches a cold start of 12 at 4 minutes: keep warm up to the break-even time and retire after it.
- **GA**: Chart H. The pair of costs is the vector with null coefficients h·s and w/s. Its square 4·h·w is the same for every s, a boost slides it along that hyperbola, and the total cost is its e₁ part, least where the two null coefficients are equal.
- **Compose**: Prices come from HOST-COST-1 and are stated, not measured. For whole spare counts s ≥ 1, compare the floor and ceiling of √(w/h) after raising each to at least one. A preparation is scored on what was known before the arrival.
- **Witness**: `examples/atlas/host.rs` (`standby`) calls `geometric_mean` and `Work::bill`.
- **Evidence**: `docs/research/coordination/readiness.md`; [HOST.ADV.M and HOST.ADV.G](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/advisory.md) (display only with a current, eligible observation and an estimated saving above its error); `src/experimental/advisory.rs`; `src/experimental/readiness.rs`.

## HOST.QUEUE — A queue is a shift with a floor

- **Arrow**: shift + projection; carries.
- **Information**: Carries the backlog. The floor at zero forgets: an empty queue no longer knows whether it started at 0 or at 1.
- **Status**: proved: summaries of stretches join exactly, and total waiting equals the backlog summed over rounds for first come, first served.
- **Plain**: With arrivals a and service s in a round, the backlog L becomes the larger of L + a − s and 0. Any stretch of rounds acts as L ↦ max(L + n, b) for a net change n and a floor b, and two stretches join as (n₁ + n₂, max(b₁ + n₂, b₂)). Two numbers therefore summarize any stretch and saved summaries can be replayed from any start. Each unit adds one to the backlog for every round it waits, so waiting summed over units equals backlog summed over rounds.
- **GA**: Chart L. Without the floor a stretch is translator(n). The floor is a projection that merges different starts and has no versor.
- **Compose**: Summaries of adjacent stretches join in time order. A backlog read late must be corrected by what was cleared since the reading; the replay does not test that correction, because its delayed arm abstains. A live rule for how much to clear missed its stated gates, and permission to clear stays separate from its expense.
- **Witness**: `examples/atlas/host.rs` (`queue`) calls `Partition::{from_ends, locate}` to date each arrival and checks the join on two cuts of six rounds. For all ten ranks in order, keep the current round and its two ends: advance past every end at or below the rank, including empty rounds. This reads each end once. For the last rank alone, binary search reads fewer ends. Run `cargo test --locked --offline --features experimental --example atlas ordered_arrival_addresses -- --nocapture` to compare both with expanded addresses, including a decrease that falls back to `locate`.
- **Evidence**: `docs/research/coordination/readiness.md`; [price a readiness hint against the same queue without it](https://github.com/infimalabs/morph/blob/HEAD/docs/research/coordination/task-arrivals.md#what-is-a-readiness-hint-worth).

## HOST.CAPS — Several limits at once

- **Arrow**: projection; forgets.
- **Information**: Forgets demand above a limit, and a pooled total forgets how the pool was divided.
- **Status**: proved: one pooled limit serves at least as much as separate limits, floors followed by weighted spare conserve the budget, and a cost point above the chord of its neighbors is never the cheapest.
- **Plain**: Served work is the smaller of demand and limit. Demands 3 and 1 under two limits of 2 serve 3; under one pooled limit of 4 they serve 4. Committed floors come first and the spare is divided by weight: floors 2, 1, 1 with six spare units at 3:2:1 give 5, 3, 2. With two prices, the cost pairs (0, 4), (3, 3) and (4, 0) are each unbeaten on both counts, yet (3, 3) is never the cheapest at any positive prices.
- **GA**: Chart E(2). The side of the chord is the sign of an outer product: the wedge of the two differences from (0, 4) has coefficient −8, so the middle point lies outside the hull of the other two. A bill is a scalar product with the price reader and is least at a corner of the hull.
- **Compose**: The spare is divided by CORE.WEIGHTS and priced by HOST-COST-1. A hard budget on movement and a price on movement are different constraints. With several resources the first item in line may not fit while a later one does.
- **Witness**: `examples/atlas/host.rs` (`caps`) calls `Weights::ends` through `ends`.
- **Evidence**: [CORE.WEIGHTS](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/weights.md); `docs/research/coordination/readiness.md`.

## HOST.HOLDOUT — A choice must survive records it was not made on

- **Arrow**: reading; forgets.
- **Information**: Forgets all but the sign of a difference of two bills, and says nothing about records that were not read.
- **Status**: proved for the example. finite outcome: in the recorded replay no candidate passed in every held-out block.
- **Plain**: A candidate and a baseline each leave a work record on a tape, and the verdict at given prices is the sign of the price list applied to their difference. With waits at 16, the candidate saves 5 waits for 2 moves on one tape and 3 waits for 2 moves on another, so the verdicts flip at move prices 40 and 24. Between those prices it wins one tape and loses the other, and at 32 the pooled bills tie. A setting chosen on one stretch is tested on a later one, with every decision using only earlier data. A second layer that picks among shadow policies pays for each shadow it runs and was worse than a fixed rule once charged.
- **GA**: Chart E(2). The verdict is the sign of a scalar product, and it flips on the line orthogonal to the difference vector. Two tapes give two lines, and prices between them split the verdict.
- **Compose**: After HOST-COST-1. A mechanism with nothing to set is judged in three views: against a tuned rival, against itself across regimes, and by what it costs to carry. A verdict holds for its stated prices and tapes only.
- **Witness**: `examples/atlas/host.rs` (`holdout`) calls `Work::bill` on two tapes at three move prices.
- **Evidence**: `docs/research/coordination/readiness.md`; [HOST.MODE.M and HOST.MODE.G](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/mode.md) (a protocol fixed before scoring); `examples/readiness.rs`.

## HOST.STAKE — Growth is a geometric mean

- **Arrow**: ratio; keeps.
- **Information**: Keeps. Each round multiplies wealth by a known factor and the factors compose as ratios.
- **Status**: proved for fixed stakes below the entire wealth: if the fraction of wins tends to p, the long-run growth factor per round is the geometric mean of the two outcomes weighted by p and 1 − p.
- **Plain**: At even money, staking a fixed fraction f with 0 ≤ f < 1 multiplies wealth by 1 + f or 1 − f. Independent rounds with the same win chance p give limiting win frequency p almost surely; a per-round chance alone does not. The growth factor per round tends to (1 + f)^p·(1 − f)^(1−p). At p = 3/4 and f = 1/2 it is 1.1398, the best of the tenths. At f = 0.9 the one-round expected factor is larger, 1.45, but the long-run factor is about 0.91: wealth shrinks. Other objectives select other stakes.
- **GA**: Chart H. Rounds are boosts; three wins and a loss at half stake compose to boost(4·ln g), and g is the fourth root of 1.5³·0.5.
- **Compose**: Rounds compose as CORE.SCALE. The mean is geometric because wealth composes by multiplication (CORE.MEAN).
- **Witness**: `examples/atlas/host.rs` (`stake`) calls `LogScale::{fraction, compose, factor}`.
- **Evidence**: [CORE.SCALE](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/ratio.md); `examples/stake.rs`.

## HOST.TREE — Grants down a tree

- **Arrow**: projection; carries; multi-scale.
- **Information**: Carries one credit at every node. A branch total forgets its leaves: branch averages 4.5 and 5 hide the leaves 9, 0 and 5, 5.
- **Status**: proved: each split conserves its offer. Starting even and carrying credit at each split, each recipient's cumulative grant stays within half a unit of its represented entitlement on the units that reached that split, not its nominal share at the root.
- **Plain**: Each binary split divides the units it receives with CORE.CREDIT.GRANT and keeps its own credit. Seven units halved twice reach four leaves as 2, 2, 2, 1. A parent that keeps one unit of a quota of 7 and hands 3, 2, 1 down has conserved it. Going up, a branch average is a reader of the leaves. Weight branch averages by their leaf counts to recover the overall average; equal branch counts make that the unweighted mean. The branch with the higher average need not hold the best leaf.
- **GA**: Chart E(4). Branch totals are grade-1 readers on the space of leaves. Reporting upward projects onto their span, and the pattern inside a branch lies in the kernel.
- **Compose**: Grants compose down the tree, each level through its own carried credit. Averages going up are arithmetic and weighted by counts. A budget that ends nested decisions is a quota handed down in the same way.
- **Witness**: `examples/atlas/host.rs` (`tree`) calls `credit::Share::of`, `Credit::grant` and `Weights::ends`.
- **Evidence**: [CORE.CREDIT.GRANT](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/credit/grant.md); `src/credit.rs`.

## HOST.MEMORY — What a count of a record cannot remember

- **Arrow**: reading; forgets.
- **Information**: Forgets order beyond the lags that are read. Two records can agree on the count of ones and on adjacent pairs and differ two apart.
- **Status**: proved for the lag counterexample. In 300 one-unit grants at a represented share of about 0.382, the replay finds exactly n + 1 distinct windows of length n for n = 1 through 6. With fixed share and one-unit offers, the Rust carry is periodic on its dyadic grid. With an exact irrational share, the ideal carry instead has [Sturmian complexity](https://github.com/infimalabs/morph/blob/HEAD/docs/research/cameras/extension-boundaries.md#when-does-a-list-of-ratios-become-a-program): exactly n + 1 distinct length-n windows for every n ≥ 1, the minimum for a non-ultimately periodic word.
- **Plain**: A record is a list of 0s and 1s and its lag-k count is the number of positions where it has a 1 both here and k later. The records 00110011 and 00010111 agree at lags 0 and 1 (4 and 2) and differ at lag 2 (0 against 2). A reader that keeps lags up to k cannot tell apart records that agree on them, so a regime that returns is recognized only by a reader that kept a key for it. The finite grant replay uses the represented value of 1/φ² as its test schedule.
- **GA**: Chart E(3). Each lag is one reader and the readings form a vector. The two records are separated by the vector (0, 0, −2): only the third reader sees the difference.
- **Compose**: Lag counts add over adjacent stretches when the pairs that straddle the join are counted too. Cross terms between two different records belong to SENSE.ALIGN.
- **Witness**: `examples/atlas/host.rs` (`memory`) calls `credit::Share::from_fraction` and `Credit::grant`.
- **Evidence**: [CORE.CREDIT.GRANT](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/credit/grant.md); `examples/atlas/host.rs`.
