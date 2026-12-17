# Does plastic's second way to split pay when blocks must split and rejoin?

**Plastic’s second split helped when the allocator had to stay on a ladder. If exact sizes were allowed, the plain allocator refused less work overall.** The three plastic allocators offered identical block sizes to identical requests. What changed was how a free block could be cut and how its pieces could rejoin. The [results](#results) count units turned away, not time saved. No default or library code changed.

```sh
cargo run --offline --release --example two_splits
```

If splitting a block costs you something, see [a price per operation versus a hard limit](#a-price-per-operation-versus-a-hard-limit). Those two choices give different reasons to use a ladder.

## The question, starting from nothing

An **arena** is a row of 100,000 units. A **request** asks for a whole number of units and keeps them for a number of ticks. If nothing fits when it arrives it is **refused**: turned away for good, with no queue and no second try. The bill is the number of units refused.

A **ladder** is a fixed list of sizes, its **rungs**. An allocator on a ladder only ever holds blocks whose size is a rung. A request gets the smallest rung that holds it, or a larger one, and whatever it holds beyond what it asked for is waste. A **split law** says which two smaller rungs a rung may be cut into; joining is the same law run backward. Doubling cuts a rung into two of the rung below. That is the buddy system described by [Knowlton (1965)](https://dl.acm.org/doi/10.1145/365628.365655). Golden cuts a rung into the rungs one and two below, 34 into 21 and 13. That is the Fibonacci system introduced by [Hirschberg (1973)](https://dl.acm.org/doi/abs/10.1145/362375.362392).

Plastic's whole-number ladder runs 9, 12, 16, 21, 28, 37. It obeys two laws at once. A rung is the rungs two and three below: 37 is 21 and 16. It is also the rungs one and five below: 37 is 28 and 9. The handbook proves that plastic has exactly these two and golden has one: see [How many ways can two powers make one?](../../handbook/arithmetic.md#how-many-ways-can-two-powers-make-one).

The two laws are of two kinds.

- The first cuts a rung into **two rungs next to each other**, so the two pieces are close in size.
- The second cuts off **the next rung down** and leaves a small remainder. In the range of requests tested, this lets the allocator trim a fitting block to the smallest rung the request needs. The integer ladder has a bottom: the second law alone does not split a block of two into ones.

In symbols, a number $x$ with $x+1=x^k$ gives the first kind. Divide by $x^k$ and $1=x^{1-k}+x^{-k}$: the rungs $k-1$ and $k$ below. A number with $x-1=x^{-l}$ gives the second. Divide $x=1+x^{-l}$ by $x$ and $1=x^{-1}+x^{-l-1}$: the rungs one and $l+1$ below. [Aarts, Fokkink and Kruijtzer (2001)](https://www.nieuwarchief.nl/serie5/pdf/naw5-2001-02-1-056.pdf) proved that the only real numbers above one that satisfy both, for some positive whole numbers $k$ and $l$, are golden and plastic. They called such numbers morphic; [the two-sided rule](../../identities/numbers.md#one-unit-up-and-one-unit-down-are-both-whole-powers) gives both exponents. Golden's two are the same law. Plastic is the one ladder on which they are two different laws.

So this trial asks a narrow form of a wide question. Does the property that defines the morphic numbers do any work here that a neighboring number cannot copy?

## What reaches a receiver when the cut changes?

Give a junction one unit of flow per tick. Plastic offers **two exact cuts on the same scale**: about 57:43 and 75:25. Keep the larger share on branch A. Switching cuts transfers about 0.185 of the input from B to A. These are two choices, not two independently adjustable shares: what one branch gains the other loses. The [power identities](../../identities/numbers.md#the-rule-has-an-adding-half-and-a-subtracting-half) fix the shares. They do **not** fix the travel time on either branch.

Run `cargo run --offline --example plastic_flow`. The [synthetic trace](../../../../examples/plastic_flow.rs) starts with both paths empty. Supply one unit per tick for eight ticks, then 1.25 for eight, then one for eight. Stop and drain. The switching rule sees only the current input: use 75:25 above one and 57:43 otherwise. Already-dispatched flow keeps its path and arrival time. This rule is imposed for the experiment, not a built-in forecast or a controller that senses pressure.

| Cut used during the surge | Travel time on A / B (ticks) | Peak received during surge | Minimum received during return | Ticks above 1.25 / below 1 during those windows |
|---|---:|---:|---:|---:|
| Either plastic cut held throughout, tested separately | 1 / 5 | 1.250000 | 1.000000 | 0 / 0 |
| Switch from 57:43 to 75:25, then back | 1 / 5 | 1.373757 | 0.876243 | 4 / 4 |
| Same switch | 2 / 3 | 1.373757 | 0.876243 | 1 / 1 |
| Same switch | 2 / 2 | 1.250000 | 1.000000 | 0 / 0 |
| Ordinary switch, A's share from 4/7 to 3/4 and back | 1 / 5 | 1.366071 | 0.883929 | 4 / 4 |

**Why can the receiver get more than was just sent?** New flow on fast A meets older flow on slow B. On the rise that is $1.25(0.754878)+0.430160$; on the return it is $0.569840+1.25(0.245122)$, using rounded shares. Holding the delays fixed isolates the cut change. Holding the cuts and their switching rule fixed but changing the delays changes how long the mismatch lasts. After draining, all surge runs deliver the same 26 units. The unchanged one-unit control delivers 24. The command checks at every tick that input so far equals output plus flow still in transit, to $10^{-12}$ units.

**Which direction can a sensor see?** In branch coordinates the change of cut at fixed total is proportional to $e_A-e_B$. A meter adding A and B at the fork cannot see it; a meter subtracting them can. With one unit entering, the difference rises from 0.139681 to 0.509755. For the *merged* signal, equal travel times hide the change again. Keeping the branch labels or arrival times can matter more than keeping extra digits of the total.

**Is that pressure?** It is a current difference. To illustrate the extra assumption, put independently metered outlets across linear loads draining to the same reference pressure. In units where A's resistance is one, equal resistances give a pressure difference equal to A minus B. If B instead has twice A's resistance, that difference is A minus **twice** B: it changes **sign**, from −0.290479 to +0.264633, on the same unit input. Without loads, reference pressures and a mechanism enforcing the split, pressure cannot be inferred from the shares. No physical pressure was measured.

The moving split can concentrate delivery around a change, or cause an unwanted overshoot. An ordinary nearby split does it too. Plastic supplies two exact settings that stay on its power ladder; whether switching at either point earns its cost depends on what the receiver needs and what the caller can know in time.

**How many fast bytes buy a preview?** Suppose only the fast prefix of a 37-byte batch arrives before the deadline. A 25-byte thumbnail at the front misses it with $21+16$ and fits with $28+9$. If any split is allowed, $25+12$ moves only four extra bytes instead of seven. With a fast cap of 28, no cut delivers a 30-byte thumbnail in time. Rejoining the ranges by listing them in order suffices for a reader that accepts fragments; it does not make separate buffers contiguous.

## What was run

The [trial source](../../../../examples/two_splits.rs) defines the size limits, seeds, loads, integer recurrences and rounding. These are setup choices; measured figures appear under [Results](#results).

Nine ladder arms. The three plastic arms share one list of sizes and differ only in which laws they may use.

| Arm | A rung is cut into | Kind of law |
|---|---|---|
| doubling | two of the rung below | two equal pieces |
| golden | the rungs one and two below | both kinds in one law |
| plastic, first law | the rungs two and three below | rungs next to each other |
| plastic, second law | the rungs one and five below | the next rung down |
| plastic, both laws | either way | both kinds, as two laws |
| the 1.4656 ladder | the rungs one and three below | the next rung down |
| the 1.3803 ladder | the rungs one and four below | the next rung down |
| the 1.2852 ladder | the rungs one and six below | the next rung down |
| the degree-four ladder | the rungs three and four below | rungs next to each other |

The last four are there so that a finer step is not mistaken for the second law. Plastic's top two rungs stand as 1.3247 to one. The 1.3803 and 1.2852 ladders sit either side of that among ladders that cut off the next rung down. The degree-four ladder is the next finer ladder that cuts into rungs next to each other.

Two more kinds of arm run beside them.

- **Sizes only.** Each ladder's sizes, served with no ladder bookkeeping. A request is rounded up to a rung and taken from the low end of the smallest free range that fits, and a freed range joins its free neighbors. This separates what a ladder's sizes cost from what its laws cost.
- **The reference: no ladder.** The same plain allocator, serving the exact size asked.

Each ladder arm runs under two placement rules and two rejoining rules.

- **Least waste.** Among the free blocks that hold the request, take one that can be cut down to the smallest rung still holding it; of those, the smallest.
- **Smallest block.** Take the smallest free block that holds the request.
- Under either, the block is then cut in the fewest cuts down to the smallest rung it can reach that still holds the request. The pieces cut off go free.
- **Siblings.** A freed block rejoins only the other block of the split that made it, once that block is free and whole. The rejoined block may then rejoin its own sibling.
- **Neighbors.** A freed block joins any free block beside it when the two make a rung under the arm's laws, the larger rung if both sides do, and repeats.

There are seven workloads at four loads, 28 runs. A run sums 16 streams of 20,000 requests, one arriving each tick. The load label is a target for demand, not a measured occupancy: lifetimes are drawn so that requests would occupy roughly 50, 70, 90 or 110 percent of the arena if all were accepted. Every arm sees the same streams from fixed seeds. Nothing reads a clock. Each run is computed on its own and printed in a fixed order, and two runs of the command printed the same text.

Four workloads are **scaled**. Each of the 16 streams multiplies the sizes below by its own factor, from a half to nearly two in equal ratios, so that no ladder's rungs sit on the size limits in every stream.

- **Even sizes.** 16 to 1,024 units, every size equally likely.
- **Mostly small sizes.** One of six doublings of 16 chosen evenly, then a size chosen evenly inside it.
- **Nine small and long-lived to one large.** Nine in ten ask for 16 to 64 units and live four times as long. One in ten asks for 512 to 1,024.
- **Sizes change halfway.** 16 to 128 units for the first half of the stream, then 256 to 1,024. At the change the old blocks are still held while the new ones arrive, so the load passes its stated figure for a while.

Three workloads sit **on named rungs** and are not scaled: sizes drawn evenly from doubling's rungs 16 to 1,024, from golden's rungs 21 to 987, and from plastic's rungs 16 to 1,081. Each favors one ladder by design, so they are reported apart.

## Results

### Does the second law pay?

Decided on whole refused units, run by run: plastic with both laws against the better of plastic with either law alone. A gap is a share of the units asked in that run.

> under the four pairs of rules together, 112 comparisons: 97 won, 11 tied, 4 lost

| Placement and rejoining | Workloads | Won | Tied | Lost | Most won by | Most lost by | Refused: first / second / both |
|---|---|---:|---:|---:|---:|---:|---:|
| least waste, siblings | all workloads | 27 | 1 | 0 | 9.25% | 0.00% | 16.71% / 16.05% / 12.07% |
| least waste, neighbors | all workloads | 27 | 1 | 0 | 29.49% | 0.00% | 23.91% / 23.18% / 14.45% |
| smallest block, siblings | all workloads | 22 | 5 | 1 | 6.74% | 0.10% | 13.29% / 16.05% / 12.07% |
| smallest block, neighbors | all workloads | 21 | 4 | 3 | 22.01% | 0.84% | 18.81% / 23.18% / 14.45% |
| smallest block, siblings | scaled workloads | 13 | 2 | 1 | 2.13% | 0.10% | 14.72% / 18.69% / 14.17% |
| smallest block, siblings | workloads on named rungs | 9 | 3 | 0 | 6.74% | 0.00% | 11.12% / 12.03% / 8.89% |

The last two rows separate the hardest test: smallest block with sibling rejoining was the pair under which a single plastic law did best overall.

**The second law pays.** The gain over the first law alone is modest on the scaled workloads and larger on the named rungs.

### Each arm against the best arm known afterwards

The best arm in a run is whichever refused the fewest units, picked after the fact. The exact-size reference won or tied except on doubling’s own rungs at the two highest loads:

| Workload | Load | Best arm (first if tied) | Units refused | Exact-size reference refused |
|---|---:|---|---:|---:|
| sizes on doubling's rungs | 90% | doubling (least waste, siblings) | 2095616 | 2400512 |
| sizes on doubling's rungs | 110% | doubling (least waste, siblings) | 13903936 | 14377408 |

The worst gap is the largest gap to the best arm in one run, as a share of that run's units asked. The mean gap is the gaps of all runs added, as a share of all units asked. The two placement rules gave the same bill in every run for seven of the nine ladders, every one except plastic's first law and the degree-four ladder; those seven have one row for both placements.

| arm | refused in all | share of all asked | worst gap to the best, as a share of that cell's asked | mean gap | cells where it is best or ties the best |
|---|---:|---:|---:|---:|---:|
| no ladder (the reference) | 192657417 | 7.06% | 0.51% | 0.03% | 26 of 28 |
| the degree-four ladder: its sizes only, from plain ranges | 284805668 | 10.44% | 8.07% | 3.41% | 6 of 28 |
| plastic: its sizes only, from plain ranges | 295265104 | 10.82% | 9.93% | 3.79% | 9 of 28 |
| the 1.2852 ladder: its sizes only, from plain ranges | 305468088 | 11.20% | 10.46% | 4.16% | 6 of 28 |
| plastic, both laws (smallest block, siblings) | 329350546 | 12.07% | 12.35% | 5.04% | 6 of 28 |
| the 1.3803 ladder: its sizes only, from plain ranges | 358152990 | 13.13% | 17.77% | 6.10% | 6 of 28 |
| plastic, first law (smallest block, siblings) | 362608054 | 13.29% | 18.37% | 6.26% | 5 of 28 |
| the 1.4656 ladder: its sizes only, from plain ranges | 385213185 | 14.12% | 17.96% | 7.09% | 6 of 28 |
| the degree-four ladder (smallest block, siblings) | 385532842 | 14.13% | 20.50% | 7.10% | 4 of 28 |
| plastic, both laws (smallest block, neighbors) | 394173003 | 14.45% | 31.27% | 7.42% | 4 of 28 |
| golden: its sizes only, from plain ranges | 419340182 | 15.37% | 23.49% | 8.34% | 5 of 28 |
| the 1.4656 ladder (smallest block, siblings) | 435675999 | 15.97% | 20.92% | 8.94% | 0 of 28 |
| plastic, second law (smallest block, siblings) | 437699959 | 16.05% | 22.50% | 9.01% | 1 of 28 |
| golden (smallest block, siblings) | 439021114 | 16.09% | 24.75% | 9.06% | 1 of 28 |
| the 1.3803 ladder (smallest block, siblings) | 447728460 | 16.41% | 22.80% | 9.38% | 0 of 28 |
| plastic, first law (least waste, siblings) | 455727052 | 16.71% | 34.01% | 9.67% | 1 of 28 |
| the 1.2852 ladder (smallest block, siblings) | 479292847 | 17.57% | 25.58% | 10.54% | 0 of 28 |
| doubling (smallest block, siblings) | 487211048 | 17.86% | 27.23% | 10.83% | 5 of 28 |
| doubling: its sizes only, from plain ranges | 493645118 | 18.10% | 26.58% | 11.06% | 3 of 28 |
| the degree-four ladder (smallest block, neighbors) | 504362611 | 18.49% | 42.41% | 11.46% | 2 of 28 |
| the degree-four ladder (least waste, siblings) | 506772585 | 18.58% | 39.45% | 11.54% | 0 of 28 |
| plastic, first law (smallest block, neighbors) | 513180683 | 18.81% | 50.52% | 11.78% | 5 of 28 |
| golden (smallest block, neighbors) | 518921016 | 19.02% | 36.76% | 11.99% | 2 of 28 |
| doubling (smallest block, neighbors) | 610882933 | 22.40% | 46.24% | 15.36% | 3 of 28 |
| the 1.4656 ladder (smallest block, neighbors) | 621141981 | 22.77% | 50.49% | 15.74% | 0 of 28 |
| plastic, second law (smallest block, neighbors) | 632309231 | 23.18% | 54.32% | 16.15% | 1 of 28 |
| the 1.3803 ladder (smallest block, neighbors) | 642924948 | 23.57% | 52.13% | 16.54% | 0 of 28 |
| plastic, first law (least waste, neighbors) | 652103935 | 23.91% | 56.05% | 16.87% | 1 of 28 |
| the 1.2852 ladder (smallest block, neighbors) | 690109203 | 25.30% | 54.26% | 18.27% | 0 of 28 |
| the degree-four ladder (least waste, neighbors) | 741412011 | 27.18% | 57.11% | 20.15% | 0 of 28 |

**Plastic with both laws refused the least of any ladder arm, and the reference refused less than every ladder arm in total.**

### Where the lead comes from

Each column is the share of units refused on that workload, across its loads. The extra plastic row isolates the choice of rejoining rule.

| arm | even sizes | mostly small sizes | nine small and long-lived to one large | sizes change halfway, small to large | sizes on doubling's rungs | sizes on golden's rungs | sizes on plastic's rungs |
|---|---:|---:|---:|---:|---:|---:|---:|
| no ladder (the reference) | 5.96% | 6.54% | 13.62% | 11.85% | 4.52% | 4.86% | 5.48% |
| plastic: its sizes only, from plain ranges | 10.28% | 10.60% | 17.08% | 17.04% | 8.76% | 8.65% | 5.48% |
| plastic, both laws (smallest block, siblings) | 11.20% | 11.43% | 18.21% | 19.18% | 10.24% | 10.18% | 6.11% |
| plastic, both laws (smallest block, neighbors) | 11.15% | 11.13% | 18.77% | 33.65% | 10.45% | 9.43% | 5.82% |
| plastic, first law (smallest block, siblings) | 11.83% | 12.04% | 18.94% | 19.52% | 14.10% | 12.45% | 6.58% |
| the degree-four ladder (smallest block, siblings) | 11.24% | 11.48% | 18.21% | 18.91% | 15.95% | 13.39% | 13.04% |
| golden (smallest block, siblings) | 14.23% | 14.57% | 24.22% | 22.30% | 19.51% | 5.19% | 17.06% |
| doubling (smallest block, siblings) | 17.61% | 18.12% | 29.95% | 25.31% | 4.31% | 14.75% | 20.53% |

On the four scaled workloads plastic with both laws and the degree-four ladder are close: plastic refused less on two, the two agree to the two decimal places shown on one, and the degree-four ladder refused less on one. Plastic's lead over that ladder in the total comes from the three workloads on named rungs, two of which are not plastic's own. Among those three workloads, each of the doubling, golden and two-law plastic arms using smallest-block placement and sibling rejoining had its own lowest refusal rate on its own rungs. That is a comparison across workloads for the same arm, not a win over the exact-size reference.

### Why both laws help

These meters stop after the last arrival tick. The allocator then returns outstanding blocks to check that the arena is whole; neither the remaining occupancy nor these final joins count in the table.

| arm | of the units held, the share nobody asked for | splits and joins for each request |
|---|---:|---:|
| no ladder (the reference) | 0.00% | 1.19 |
| plastic: its sizes only, from plain ranges | 10.08% | 0.90 |
| plastic, both laws (smallest block, siblings) | 10.09% | 0.45 |
| plastic, second law (smallest block, siblings) | 10.07% | 0.75 |
| plastic, first law (least waste, siblings) | 12.45% | 0.62 |
| plastic, first law (smallest block, siblings) | 16.39% | 0.20 |
| the degree-four ladder (smallest block, siblings) | 18.55% | 0.17 |
| golden (smallest block, siblings) | 19.81% | 0.28 |
| doubling (smallest block, siblings) | 25.29% | 0.15 |

The counts are measured. The explanation that follows is a reading of them.

- With the second law a fitting block can be trimmed to the exact rung for every request size in this trial, so plastic with both laws wastes about what its sizes alone waste.
- The first law alone cannot step down one rung. Under smallest block it holds more than was asked. Under least waste it cuts larger blocks to avoid that, and refuses more.
- The second law alone trims exactly, but each cut leaves a piece five rungs down. It makes more splits and joins for each request than both laws do, and refuses more.

The cost of a ladder's bookkeeping beyond its sizes, in points of the units asked. Each ladder is shown under its best pair of rules, picked after the fact.

| ladder | refused with its sizes only | refused under its best pair of rules, known afterwards | the difference, in points of the units asked |
|---|---:|---:|---:|
| doubling | 18.10% | 17.86% (least waste, siblings) | −0.24 |
| golden | 15.37% | 16.09% (least waste, siblings) | +0.72 |
| the 1.4656 ladder | 14.12% | 15.97% (least waste, siblings) | +1.85 |
| the 1.3803 ladder | 13.13% | 16.41% (least waste, siblings) | +3.28 |
| plastic, second law | 10.82% | 16.05% (least waste, siblings) | +5.22 |
| the 1.2852 ladder | 11.20% | 17.57% (least waste, siblings) | +6.37 |
| plastic, first law | 10.82% | 13.29% (smallest block, siblings) | +2.47 |
| the degree-four ladder | 10.44% | 14.13% (smallest block, siblings) | +3.69 |
| plastic, both laws | 10.82% | 12.07% (least waste, siblings) | +1.25 |

Finer spacing did not always reduce refusals. In the sizes-only column, the ladder that cuts one and six rungs down has finer spacing than plastic and refused more. On plastic’s own size list, imposing both laws together cost less than imposing either single law.

### Which rejoining rule

> rejoining siblings refused fewer units in 18 of 18 rows

This compares aggregate refusals on each ladder under each placement, not every individual run. For plastic with both laws, the workload that switches from small to large requests shows the cost of neighbor rejoining. One possible explanation: blocks joined out of their original pairs cannot always reassemble into large rungs.

**Which cut has to survive?** Start with one block of 37. Take 16, then 12, then 9. Or take 28 and 9, give back the 28 and take 16 and 12 from it. Both rows are full. Every address, size and owner can agree:

$$16\mid(12\mid9)\qquad\text{or}\qquad(16\mid12)\mid9.$$

Give back 16 and 12. Can I have 28? Under the sibling rule, only in the second row. In the first, 12 is waiting for 9. Under the neighbor rule, yes in both. One bit separates the two histories. Whether it earns a place depends on which joins we allow.

The sibling rule needs the tree still standing, not a log of cuts. Mark each block **root**, **left** or **right**. When a block splits, leave its mark on the new boundary and mark the two pieces left and right. Two adjacent blocks marked left then right must be siblings: if the second were just the first piece of a split sibling, it would be a left child. On reunion, give the whole the mark from the disappearing boundary. The outside boundaries stay put. The same operation works inside either child, however deep the cuts go.

Under the sibling rule, every difference in the live tree can matter. Start with every piece held. If two trees on that row differ, pick a span that was a whole subtree in just one. Give back exactly that span and ask for its full width. Only that tree can serve it. The order of cuts on separate branches, by contrast, need never be recovered.

Replay the two rows and every span of eight unit blocks under halving with `cargo test --locked --offline --example two_splits`.

### A price per operation versus a hard limit

Suppose you must choose one arm for the whole trial. Count a refused unit as one unit of cost and charge the same nonnegative fee for every counted split or join. The bill is **refused units + fee × operations**. This prices the recorded choices after the fact; it does not change how any arm serves a request.

The first six rows cover every price winner. Both endpoints are included: at a shared boundary either arm is cheapest. Each fraction reads **extra units refused / operations avoided** by switching to the next arm. The two doubling placements tie throughout their interval.

| Fee from | Fee through | Arm | Units refused | Splits and joins |
|---:|---:|---|---:|---:|
| 0 | 169950637/8823542 | no ladder (the reference) | 192657417 | 10635977 |
| 169950637/8823542 | 22924788/283319 | plastic, first law (smallest block, siblings) | 362608054 | 1812435 |
| 22924788/283319 | 118829769/280602 | the degree-four ladder (smallest block, siblings) | 385532842 | 1529116 |
| 118829769/280602 | 106520322/129252 | the degree-four ladder (smallest block, neighbors) | 504362611 | 1248514 |
| 106520322/129252 | unbounded | doubling (least waste, neighbors) | 610882933 | 1119262 |
| 106520322/129252 | unbounded | doubling (smallest block, neighbors) | 610882933 | 1119262 |
| never | never | plastic, both laws (least waste, siblings) | 329350546 | 4022137 |
| never | never | plastic, both laws (smallest block, siblings) | 329350546 | 4022137 |

**A fee never picks both plastic laws; a hard limit can.** At the operation count in the last two rows, no tested arm that stays within that limit refuses fewer units. The exact-size arm refuses less but exceeds the limit; plastic’s first law alone does less work but refuses more. A hard limit excludes an over-budget choice outright. A fee lets it buy its way back in.

These are totals on generated requests, not a per-request work or latency guarantee. Searching for a free block, maintaining the allocator’s indexes and settling the arena after the last arrival are outside the work meter. If a split and a join cost different amounts, use their separate counters; the switch prices here no longer apply. Without a host measurement or a hard operational constraint, keep the exact-size reference as the baseline.

## Numbers configured

A caller configures **none**. The command takes no arguments.

No arm has a number tuned to it. An arm is its split laws and a pair of rules, and nothing else. The built-in numbers belong to the trial, not to an arm.

| Built-in number | The work it does |
|---|---|
| 100,000 units | The size of the arena every arm shares. |
| 20,000 requests a stream | Long enough for the arena to fill and turn over many times. |
| 16 streams and their 16 scale factors | Move the size limits so they do not sit on one ladder's rungs. |
| Loads 50, 70, 90 and 110 percent | Run from an arena with room to spare to one asked for more than it has. |
| Base sizes 16 to 1,024 | Keep a request small beside the arena, between about one part in six thousand and one part in a hundred before scaling. |
| One large in ten, small living four times as long | Make the workload in which long-lived small blocks sit among short-lived large ones. |
| A life drawn evenly from one tick to about twice the usual life | Spread departures so blocks do not leave in the order they came. |
| Fixed seeds | Give every arm the same requests on every run. |

## What this adds, and what it leaves untested

- [The ladder record](../../handbook/scales.md#integer-ladders-when-do-exact-splits-buy-legal-blocks) measured the waste from rounding one request of each size up to a rung. It concluded to keep the recurrence as a research tool unless a caller with flexible block sizes showed a benefit under placement and rejoining. This trial supplies placement and rejoining. That conclusion stands: here no ladder beat having none on refused units, except doubling on doubling's own rungs at the two highest loads.
- [The record of the two splits](../../handbook/arithmetic.md#how-many-ways-can-two-powers-make-one) proves plastic has exactly two. This trial puts the second to work and measures it.
- For the wide question it gives one measured case. On these requests the ladder with both kinds of law as two laws refused less than its neighbors that have one kind. The gain is small beside the cost of using any ladder.
- The streams come from fixed seeds and the page does not establish them as independent cases, so the comparisons under [Results](#results) are **not convincing**. Against a five-percentage-point improvement goal for refused share, the second split's 1.22-point reduction is **below target**. That difference of rates is not the percentage change in a bill.

Untested:

- Time. The count of splits and joins is not time, and the plain allocator's search for the smallest free range is not counted at all.
- Requests recorded from a real system.
- A caller that constrains sizes or addresses, such as the aligned power-of-two blocks of the Linux caller in the ladder record.
- Other arena sizes, stream lengths and seeds.
- Ladders whose rungs follow more than one rule, such as the weighted buddy system that [Peterson and Norman (1977)](https://dl.acm.org/doi/10.1145/359605.359626) compare with the binary and Fibonacci systems.
- Cutting a rung into three pieces.
- A neighbors rule that cuts free space afresh instead of joining it pair by pair.

We looked for a published trial of one ladder under two split laws and did not find one. That describes our search, not the literature.
