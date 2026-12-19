# Host contracts

[Mathematical handbook](../../morph.md)

<a id="hosts"></a>
## A host must earn its interpretation

Use the [Rust kernel](../../../src/lib.rs) through the [crate setup](../../../README.md#try-it). The host supplies units, decides what stays fixed, and owns permissions, whole-unit rounding and external effects. A rounded factor cannot restore a lost input; an address cannot outlive its boundaries; a restored balance cannot undo a delivered grant.

For existing operations see [grant and restart](grants.md), [ordered lookup](lookup.md) and [slot admission](capacity.md). The [shared-actuator](../recursive/common-dial.md) and [limited-governor](../recursive/governor.md) replays ask different questions: which errors can be corrected, and whether a delayed or noisy observation supports another move.

### Which inputs can a sensor supply?

`cargo run --offline --locked --release --example flux -- --sensor-inputs` uses [synthetic observations](../../../examples/flux/sensors.rs), not a live scheduler. Count and startup delay are measured; unit and throughput are declared; cap and assignment eligibility require authority.

At 1 KiB per ready worker per minute, `[1024,2048,0,1024]` bytes are `[1,2,0,1]` jobs. Reversible bit conversion leaves the bill at **19**; treating the same original numerals as jobs at one job per worker per minute gives **19,456**. Refuse a partial block, conflicting tags or an absent unit declaration.

Matched `(start,ready)` pairs `(4,6),(10,12),(15,17)` identify delay 2 on a common minute clock. Intersect the admissible nonnegative integers in $[d_i-e,d_i+e]$ for each measured delay $d_i$ with error bound $e$; require a singleton. With error 1, delays 1–3 survive; exact measurements 2 and 3 conflict. At delay 2 the fixture holds `[1,3,3,3]` workers: 10 paid minutes, 6 waiting and 3 starts at unit price, with no retirement charge at clearance. Minute 1 needs three workers; cap two, no grant or an ineligible assignment still refuses.

### An independent file format: TrueType glyph addresses

[OpenType `loca`](https://learn.microsoft.com/en-us/typography/opentype/spec/loca) gives glyph ends after decoding short entries in pairs of bytes or long entries in bytes. First select the correct face and glyph table. Given a table-relative byte, locate its `(glyph_id, offset)`; empty glyphs and the exclusive end own no byte. Given a glyph ID instead, use the parser's existing two-offset lookup.

With an approved local TrueType font, `cargo run --locked --release --example font_offsets -- /path/to/font.ttf` compares the [adapter](../../../examples/font_offsets.rs) with the parser's native ranges. Only the example needs the parser; this check makes no speed claim.

### Does repeated growth identify what to trim?

A file, its directory and the tree can all grow from one added byte. Measure the file, its siblings and the rest of the tree separately, along each path's edits. Growth or churn is not a detected maintenance defect. Compare a frozen advisory rule with plain size on disagreements and unflagged controls; a later contraction does not prove that intervening would have helped. Repeated self-generated choices cannot reveal unobserved demand independently of the inputs that drove them.

### Should a file earn room to grow from its existing foundation?

The [headroom replay](../../../examples/file_headroom.rs) covers existing bytes first, adds $H=\max(1024,\lfloor B/20\rfloor)$ for eligible size $B$, and reserves $\lfloor H/8\rfloor$ for new paths. Cumulative integer cuts conserve the rest under all six weight rules. An exact rename keeps its identity; a split can have zero net demand but still moves later quotas. Net charging avoids double-counting moved bytes but can mask an unrelated addition behind a deletion. Later sizes score the amount that persists, not the original grant or line identity.

Under equal weights a rename and a split cost zero on those rows. At the next growth, changing from four quotas to five moves 350 bytes out and 350 in: at $1/16$ per quota byte, the bill is **18,300** sixteenths, not the shortage-only 17,600. A 600-byte birth with 256 reserve bytes costs $64(600-256)+50=22{,}066$. The [generated checks](../../../examples/file_headroom/tests.rs) also distinguish lasting and temporary shortfall, conserve each nested fork and enforce reserve-only service for births.

`cargo test --locked --offline --example file_headroom`

On [later revisions of two projects](../coordination/review.md#does-moving-file-allowances-pay-on-later-revisions), compare the six rules with keeping previous grants and asking a central pool at admission.

### Intersect two views without changing their meaning

Both predicates must refer to the same frozen generation, order and rank unit. A continuous cut rounded to `[start,end)` includes the left end only; complement is in that frozen domain, not in unused word bits. Equal lengths do not align different orders.

The [intersection replay](../../../examples/intersect_views.rs) compares walks, probes, and packed words with direct counting. Broad runs favor walking; a small query into many runs can skip by search; repeated queries can reuse packed membership. A one-off pack pays to build both arrays. No timings here establish a portable cutoff.

In the same arrival order, select every third rank and intersect with the newest 64: **22** match. Leave the previous 32 unassessed and **22–32** can qualify. Intersect definite sets for the lower bound and possible sets for the upper bound; shared constraints can tighten both.

### Change the counting window after capture

At capture keep disjoint bin ends and counts, not the later query. If the query covers $m$ of a bin's $n$ sites with $k$ flags, the count lies between $\max(0,k-(n-m))$ and $\min(k,m)$. Putting the flags outside first or inside first attains the two ends. Sum the bounds: if both give the same threshold answer, no new reads are needed.

Otherwise the exact worst cost is the sum of the shorter sides of the uncertain bins, provided all arrangements consistent with the counts are possible. The [reader](../../../examples/intersect_views/late.rs) counts the smaller of the selection and its complement and subtracts from the old count when reading the latter. One probe reads one chosen flag; a changed generation cannot settle an open question.

For the lower bound choose feasible neighboring contributions $x,x+1$ per uncertain bin. Answer yes on the first $x$ distinct inside probes and the first $k-x-1$ outside, then no, until a side is exhausted. On that probe either contribution is still possible; exhausting a side takes at least the smaller side. Choose the low contributions to sum to $S$ including fixed bins, with $S<T\le S+b$ for $b$ uncertain bins: sliding neighboring pairs up one at a time reaches such an $S$. Give the first $T-1-S$ resolved bins their high choice and the others the low choice. The last bin still decides the answer. Relations between bins can break this argument.

With one flag in each of two two-site bins, “at least one in the first three” costs zero probes; “at least two” or exact count costs one; identifying both flags costs two. [Three reweighted keys](../recursive/index-benchmark.md#why-the-weights-matter) use the same distinction.

`cargo run --locked --offline --example intersect_views -- --late` asks later questions of the generated flags. `cargo test --locked --offline --features experimental --example intersect_views` checks [`flag_count`](../../../src/experimental/evidence.rs) against exhaustive probe trees and rejects stale input. Compare the [late camera question](../recursive/view-heartbeat.md#walk-the-two-points): the same two histories need no new exposure for a common magnitude bound but a separating view for the sign.

### Which side must a child remember?

On 37 ordered flags two plastic routes give `21 | (7 | 9)` and `(21 | 7) | 9` when each child points its larger piece outward. The [address kernel](../../math/partitions.md#locate-refine-compare) then works on ends `21,28,37`; the first one or two counters answer either prefix.

Keeping the larger piece on the left instead gives `21 | 9 | 7` on the short route. A flag at rank 27 or 28 gives the same counters and opposite answers for the first 28. Then [`flag_count`](#change-the-counting-window-after-capture) needs two probes in the worst case, but the old layout wins for the first **30**. If these are the only questions, keep their prefix counts directly.

**Why one more cut works.** Write $t=1/\rho$ for the reciprocal plastic number. The short rule gives children of relative widths $t^2,t^3$, the long rule $t,t^5$. Each uses its own rule again in the child containing the other cut:

$$1=t^2+(t^6+t^5)=(t^2+t^6)+t^5.$$

The new cut lies $t^3$ of the way into the short route’s right child. Without the turn, it falls inside that child’s left piece at relative position $t^3/t^2=t$, then inside the next right piece at $(t-t^2)/t^3=t^3$. The same miss returns forever on a real interval, shrinking by $t^5$ per pair of cuts. This is not an infinite delay on integer ranks.

The three counters do not retain the facing: the next short split of the middle seven is `4 | 3` or `3 | 4`, putting rank 24 on opposite sides. One stored bit preserves the history. No facing fixed at every binary node can reconcile the two: the outer cuts force flips for drops 3 and 5, no flip for 1 and 2, but the middle needs `3,3` to agree with `1,5`.

Instead restart at the completed triple with the outer pieces facing out and the middle facing the wider outside piece. Read widths $(A,B,C)$ from the wider end. Applying [`joining::short_prev`](../../../src/experimental/joining.rs) to their exclusive ends changes the widths by $D(A,B,C)=(B+C,A-B-C,B)$. After 2, 6 and 5 iterations the totals are $A,B,C$ respectively by substitution: the next row is `12,4,5 | 4,1,2 | 2,2,5` in physical order. The result recovers boundaries, not flag counts.

The replay uses $P_0=P_1=P_2=1$, $P_n=P_{n-2}+P_{n-3}$, and ends $[P_{n-2},P_{n-1},P_n]$; one inverse step decrements all indices. Stop before an end repeats. Infinite descent through positive child rows forces plastic proportions: the total along the selected powers of $D$ is bounded, and the conjugate eigenvalues of $x^3+x^2-1$ have modulus $1/\sqrt t>1$. Only the $t$ eigenvector $(t^2,t^6,t^5)$ remains. A finite descent does not force that ratio.

[Replay both routes and the next cut](../../../examples/intersect_views/late_tests.rs): `cargo test --locked --offline --features experimental --example intersect_views plastic`.

[Follow a single point](../recursive/renewal.md#can-a-dot-change-clocks-without-falling-behind) through these cuts. The receiver can change clocks without knowing the sender’s choices. Reading the widths as well recovers the starting row.

