# Does a legal rewrite reduce the bill?

* **Allocation and merge ladders.** Reuse `two_splits`' exact-size allocator and integer ladder implementations in a 100,000-unit arena. Each stream has 1,024 requests: sizes uniform in 100–600 then 600–2,400; compare a short-stay regime (uniform lives 16–96 ticks) to a long-stay regime (64–192 ticks). Both halves may overlap. Seeds 931001 onward, disjoint by regime. Same releases and eager rejoin rights: run sibling-only and adjacent legal rejoining separately. Compare exact-size best fit (contiguous neighbors, reference for allocation), buddy, short/long/both plastic, and ordinary lag pairs (1,3) and (3,4); ordinary (1,3) is the reference for the lag-ladder comparison. Within each rejoin condition every ladder keeps the same kind of split records for the same duration; exact best fit needs no kinship record. No arm gets extra temporary arena space. No overlap, negative free space, or lost held units; settle every stream. Bill = refused units + 16 per split/join. Report requested and fulfilled units, cuts, rejoins, and issued allocation receipts. These are logical records and edits, not machine writes. This tests using an exact recurrence to *size* mergeable blocks, not forecasting from five historical readings.
* **Rewrite visibility.** Replay 32 signed long edits per stream, with capacity for zero or six scratch slots, separately for scarce and ample scratch (availability probabilities ¼ or ¾). Each request has a watcher masking a random subset of bins 2–4; exposure of an intermediate watched value is forbidden. Compare direct long, three publicly visible short edits, three privately staged short edits, and ordinary atomic net-delta publication under the same observer. Preview legality before writing; refuse if publication would expose a watched bin or private staging is unavailable. All start from the corresponding legal grow/shrink endpoint. Bill = one per logical bin write and publication, plus 16 per refusal. Charge private copies and local edits; report accepted requests, refusals, writes, and peak scratch separately. Ordinary atomic delta is the reference; it may tie direct long by construction.
* **Bounded reach.** From unity, allow zero, one or two multiplicative edits on a common actuator grid: a mark `k` multiplies by the exact fraction `k/1024`, and reversing it multiplies by `1024/k`. Both menus have the same maximum mark `round(1024φ)`. Morph uses that mark and `round(1024ρ)`; the ordinary rational menu uses that mark and `round(1024×4/3)`. Targets are drawn in thousandths uniformly on [0.4,2.6] or [1.6,3.6], 32 per stream. Hit if within 3% in ratio, choose the fewest eligible edits, otherwise refuse without writing. Bill = edits + 8 per unmet target; report fulfilled count. The rational menu is the reference. Being above the squared maximum times the allowed tolerance is a shared impossibility, not evidence of relative throughput.

## Scores

Run `cargo run --locked --offline --release --example two_splits -- --control-streams` for allocation and rejoin.

**Allocation and rejoin.** All seven arms stayed inside the arena without overlapping a live interval and returned every receipt to its allocator. The exact-size arm was within 5% of the best bill on **128/128 streams in every cell**; the ordinary (1,3) ladder was within 5% on **0/128** in each. Neither reference hit the desired difficulty range. This is not evidence for a universally superior allocator. In particular, the exact-size arm has no restriction to legal ladder seams. Each column below is a ratio of *mean* bills, not a proportion of streams.

| Lifetime, ladder rejoin rights | Exact-size mean bill | Plastic short gap | Plastic long gap | Both laws gap | Ordinary (3,4) gap |
|---|---:|---:|---:|---:|---:|
| Short, siblings | 55,503 | 93.92% | 210.12% | 89.58% | 86.60% |
| Short, neighbors | 55,503 | 155.98% | 338.49% | 133.39% | 144.59% |
| Long, siblings | 422,568 | 8.76% | 17.09% | 10.80% | 7.80% |
| Long, neighbors | 422,568 | 14.70% | 28.37% | 12.02% | 12.16% |

Against unrestricted allocation the worst gaps were 155.98% for short, 338.49% for long, 133.39% for the combined menu, and 254.47% for buddy. **Research only as replacements for unrestricted best fit.** Even adding the second split does not guarantee a lower bill: under long lives and sibling joins, short alone refused 58,128,772 units versus 58,788,778 for the combined menu and used 26,232 vs 40,845 splits. These counts are across the same 128 streams. The executable prints fulfilled units, refused units and requests, split/join edits and successful receipts for every arm, not tree-node bytes or memory traffic.

**What if the caller is restricted to lag ladders?** Compare the five lag menus on the very same bills, without counting unrestricted best fit or buddy as available choices. The lag-(1,3) reference's per-stream success now has the right denominator. The mean gaps use the cheapest *fixed menu in the cell*, not a hindsight choice per stream.

| Lifetime, legal joins | Best mean menu | Short gap | Long gap | Combined gap | Lag-(1,3) gap | Lag-(3,4) gap | Lag-(1,3) within 5% of per-stream best |
|---|---|---:|---:|---:|---:|---:|---:|
| Short, siblings | (3,4) | 3.92% | 66.20% | 1.60% | 34.03% | 0% | 0/128 (0%) |
| Short, neighbors | Combined | 9.68% | 87.88% | 0% | 63.60% | 4.80% | 0/128 (0%) |
| Long, siblings | (3,4) | 0.89% | 8.62% | 2.78% | 5.12% | 0% | 52/128 (40.6%) |
| Long, neighbors | Combined | 2.39% | 14.59% | 0% | 9.55% | 0.12% | 3/128 (2.3%) |
| **Worst mean gap** | | **9.68%** | **87.88%** | **2.78%** | **63.60%** | **4.80%** | |

The combined plastic menu and ordinary (3,4) both clear the numerical 5% band **among these ladders**. Ordinary (3,4) has the cheaper mean when only siblings can rejoin; the combined menu has the cheaper mean when legal adjacent blocks can rejoin. That crossover concerns the combined arm, not each plastic law separately. The designated (1,3) reference is below the preferred 50–75% success range even in its best cell; the competing (3,4) rule reaches 128/128 on both long-lifetime cells. These finite costs reopen the combined menu for a caller with those restrictions, not as a universal recommendation. No new arrival streams were sampled for this comparison.

A rewrite with the same final bins may still expose a forbidden intermediate bin. Atomic publication hides those intermediate changes. On a bounded actuator grid a legal algebraic factorization is useful only if each intermediate mark is permitted; neither identity establishes a lower bill.

## Does exact charge imply a legal history?

A state is a multiset of pieces \(t^k\), with \(0\le k\le K\). Start from the uncut whole. One forward edge replaces a piece at exponent \(k\) by two at \(k+a,k+b\), both at most \(K\). Plastic uses offsets \((2,3)\) or \((1,5)\), with \(t=1/\rho\); golden uses \((1,2)\), with \(t=1/\phi\). In the multiset graph, equal pieces split by the same rule give one edge, not one edge per assignment of labels. All states in the table include the uncut state; forward paths include the empty path and may stop at any vertex. \(K\) is the largest allowed exponent, not the number of operations.

| Law, cap | Reachable states | Edges | Independent graph cycles | Attached faces | Integral \(H_1\) |
|---|---:|---:|---:|---:|---|
| Plastic, 10 | 89 | 282 | 194 | 393 | 0 |
| Plastic, 12 | 693 | 3,153 | 2,461 | 6,715 | 0 |
| Golden, 7 | 134 | 295 | 162 | 214 | 0 |
| Plastic, 7, ordered with persistent leaf addresses | 21 | 25 | 5 | 5 | 0 |

**Equality versus reachability.** Independently enumerate nonnegative power multisets of exact charge one: multiply by \(t^{-K}\), reduce each now nonnegative power of \(\rho\) or \(\phi\) to its integer power-basis vector, and retain precisely the multisets whose sum is that of \(t^{-K}\). The sum of coordinates of each part is strictly positive; it gives a finite integer partition problem with no reference to the edges. For plastic, the exact sets and forward-reachable sets coincide at 10 and 12. Golden 7 is a comparable finest part (\(\phi^{-7}\approx0.03444\) versus \(\rho^{-12}\approx0.03424\)), not the same number of ticks. It has **139** exact states but only **134** forward-reachable ones.

A smallest missing golden endpoint is \((3,3,3,3,6)\): \(4t^3+t^6=1\), but there is no consecutive exponent pair to undo as the last split. Split one 3 into 4 and 5 and the new multiset *is* a forward descendant of unity. All five missing endpoints have such a one-edge connection to the reachable graph. So the full exact golden graph is connected if traversed in either direction; not every vertex admits a forward-only construction. The homology table describes the forward-reachable vertices and all their allowed forward edges.

**Which loops are filled?** Attach a square for independent operations on two existing pieces in either order, requiring two copies when the exponents coincide. A repeated identical operation on indistinguishable copies gives no distinct routes. For unordered plastic also attach the same-piece diamond: short then short on the first child versus long then short on the first child; both leave offsets \(\{3,4,5\}\). These faces are generated from the rules, not simply declared for every equal endpoint. At plastic \(K=5\), removing that diamond leaves one free integral cycle. With stable left/right addresses and children in rule order, the two ends are instead \((4,5,3)\) and \((3,4,5)\); identifying them would forget which piece occupies which position. Independent splits on distinct addresses still commute.

For the integer certificate, select the discovery tree. The non-tree edge coefficients give integer coordinates in the cycle lattice (the tree closes each fundamental cycle uniquely). Reduce each signed face boundary in those coordinates using earlier pivot rows. Every nonzero pivot on these fixtures is \(+1\) or \(-1\); sign changes and integer row additions thus give unit pivots in every cycle column. Back-substitution clears the lower entries, so all nonzero Smith factors are **one**. There is neither a free summand nor torsion in these \(H_1\) groups. This abelian calculation does not count inequivalent nonabelian loops or prove an all-depth theorem. In particular, at plastic 12 there are still 1,086,624,814,892 forward paths.

**One integer whole is a weaker read.** With Padovan initial values \(1,1,1\), count the unordered nonempty selections of \(P_{20-k}\), \(1\le k\le12\), that sum to \(P_{20}=200\). Of **3,112** such multisets, **692** satisfy exact charge one; the remaining 2,420 represent 27 other algebraic charges. For example \(151+28+7+7+7=200\), but the scaled power-basis sum for exponents \((1,7,12,12,12)\) is \((8,8,6)\), not the target \((5,9,7)\). No floating-point rounding is used. The integer tally excludes the uncut state, unlike the first table.

Replay `cargo run --locked --offline --features experimental --example joining_return -- --split-histories`. The [finite checker](../../../examples/joining_return/history.rs) refuses plastic depth 14 at the fixed 1,200-state budget before inserting vertex 1,201. No endpoint count or homology is inferred from that partial graph.

## Does a second center enable the target or just reveal a missing mode?

**Inventory.** For a forward golden split at exponent \(j\), the change in the inventory polynomial is \(x^j(-1+x+x^2)\). With labelled centers, let \(E(x)\) be the piece counts received minus those sent at one center. A schedule with split counts \(q_j\) has
\[
    \text{target}(x)-\text{start}(x)-E(x)
      =(-1+x+x^2)\sum_j q_j x^j .
\]
Successive lowest coefficients force every \(q_j\) uniquely, starting with the negative constant term. For endpoint inventories with no other operations, nonnegative integer \(q_j\) with zero final residual are also sufficient: execute splits in increasing exponent order, when all lower splits have delivered their children. With transfers, a receiver must additionally check that the inventory is present at each actual exchange.

The unreachable \((3,3,3,3,6)\) above forces counts \((1,1,2,-1,1)\). Returning the same inventory gives \(E=0\); adding the same unchanged inventory at both ends also cancels, so neither can turn that \(-1\) into a forward step. For a real exchange, A starts at \((0)\) and uses splits at \((0,1,2,2,4)\) to get \((3,3,3,4,5,6)\). B brings \((3)\). A sends \((4,5)\) to B and B sends \((3)\) to A: A reaches the target and B ends at \((4,5)\). Both sides change their piece inventories; they keep their scalar charges and the combined inventory is unchanged by the exchange. This is a timed ledger operation with an available donor, not a returned catalyst or a physical coupling.

**Readout.** In a separate experiment without inventory exchange, let each of \(m\) labelled centers advance an independent pair \((a_i,b_i)\) by the same golden recurrence. A tap that adds all centers sees a single golden history. Its full-state kernel is \(\sum_i a_i=\sum_i b_i=0\), dimension \(2(m-1)\): two hidden directions for two centers, four for three. No number of readings on that tap recovers the labels, even with an exact shared clock. Give the observer the cumulative taps \(y_j(k)=\sum_{i\le j}u_i(k)\), \(1\le j\le m\). Differencing adjacent taps recovers each word; two consecutive samples of each tap on the same marked clock recover all \(2m\) seeds. For any fixed spatial tap matrix of rank \(r\), both initial vectors can vary independently in its null space and the full-state kernel has dimension \(2(m-r)\). An unmarked offset or missing frame is not a second usable sample.

Different laws change the answer: one summed, aligned tap of a quadratic golden center and a plastic center gives both sets of seeds in five samples by the [existing integer demixer](../../math/recurrences/separation.md#when-one-law-can-read-through-another); a sixth word checks the continuation, not the source identity beyond the model. A second center can therefore affect what is possible through inventory, or what is observable through tap weights or law, without either effect implying the other.

Run `cargo test --locked --offline --features experimental --example frame_rulers centers` for the exact replay of both ledgers, the kernel and two-tick inverse at two and three centers, and the coprime control.
