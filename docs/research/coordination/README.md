# Coordination studies

| Decision | What to compare |
|---|---|
| [Inspect a growing file](review.md) | A change of share, a review finding and a useful intervention are different observations. |
| [Prepare a worker](task-arrivals.md) | Price the hint before crediting the wait it saves. |
| [Price a readiness signal](readiness.md) | Compare a priced preview with on-demand and fixed hold on the same generated queue. |
| [Keep a worker](hold/README.md) | Bill the hold, the checks and the switches against the same jobs. |
| [Give a queue the next slot](activity-counts.md) | A smaller count error need not serve more work. |
| [Route with partial feedback](learned-router.md) | Distinguish an unseen alternative from an observed loss. |

## Two rulers on one order

Assign each title one unit to count titles, or its UTF-8 length to budget payload bytes. Both views use the same direct seat members in the same order. Including descendant totals would count some titles twice. The byte view excludes identifiers and delimiters; a wire budget must charge actual encoded lengths.

In the [three-title recipe](../../proofs/recipes.md#corerecipenavigate--read-a-byte-without-admitting-a-partial-title), six bytes admit only `red`, but byte 6 belongs to `green` at offset 3. A whole-record prefix may stop before the byte budget; a lookup can enter the next record. The two partitions recover the byte rank and the record ID from the full address, not from the seat alone.

## What the library promises

[Partition](../../proofs/partition.md) states and proves the cut and the address used above. Order validation is linear once. A whole-record prefix or rank lookup is a binary search; a cell's range and the reverse address take constant time. The library neither copies the ends nor allocates result records. A caller building ends from sizes must use checked sums. A streaming scan over an unknown population needs no index.

The unit, order and version belong to the caller. Refit the topics or change one width and a cached seat/offset can point somewhere else. Persist a source identity, not a transient rank. A byte offset is not necessarily a Unicode character boundary. A cosine is not a probability or a number of worker slots. `LogScale` and `split::shares` can express a preference between two sides; they cannot make the resulting fractional cut a legal place to stop. There is no privileged ratio in this probe.

### Can the same address survive a smaller index?

Yes, using an established structure. For nondecreasing ends $e_i$, put a separator bit at **$e_i+i$**, not at $e_i$. Those positions strictly increase even for empty cells. With ends `[0,2,2,5,5]`, the bits in address order are `1001100011`: each zero is one unit, each one closes one cell. A plain bitmap marking `{0,2,5}` loses the multiplicities. Even the number of cells does not disambiguate `[0,0,2,5,5]` from the original.

With zero-based bit positions, `select1(i) − i` gives end $i$. Conversely let `p = select0(r)` for unit $r$. Then `p − r` separators precede it: that is the **cell ID**, including all earlier empty cells. The offset is the number of zeroes since the preceding separator. At the final end there is no next zero, hence no address. The useful peculiarity is that selecting ones answers the boundary question and selecting zeroes answers the owner question on the **same bits**.

In `1001100011`, the fourth one is at position 8, so cell 3 ends at $8-3=5$. The third zero is at position 5, so rank 2 belongs to cell $5-2=3$.

**Why the size is bounded.** For $n>0$, $U=e_{n-1}$, choose $\ell=\max(0,\lfloor\log_2(U/n)\rfloor)$ when $U>0$, otherwise zero. The low stream has $n\ell$ bits. The last high separator is at $\lfloor U/2^\ell\rfloor+n-1$, so its stream has exactly $n+\lfloor U/2^\ell\rfloor$ bits. If $U\ge n$, the floor-log choice gives $U/2^\ell<2n$; if $U<n$, the high quotient is just $U<n$. Thus the two streams need **fewer than $n(\ell+3)$ logical bits**, before byte padding or metadata. Decoding high separator $p_i$ gives the quotient $p_i-i$; appending the stored low remainder reconstructs $e_i$ by Euclidean division, even when two values coincide. For $n=0$ both streams are empty.

This is unary gap coding and rank/select, not new mathematics. For widely spaced endpoints, **Elias–Fano** packs the low $\ell$ bits of each end separately and uses the separator trick only on `e_i >> ℓ`. [Elias (1974)](https://doi.org/10.1145/321812.321820), [Vigna's description and worked example with duplicate 8](https://vigna.di.unimi.it/ftp/papers/QuasiSuccinctIndices.pdf), and [the Rust `sux` implementation](https://docs.rs/sux/0.15.4/sux/dict/elias_fano/index.html) cover the representation, access and prior art. Morph's `Partition::rank` maps a cell and offset to a global unit; it is **not** bitvector rank, which counts marked bits in a prefix.

**Decision:** a payload bound is not a faster lookup, a smaller whole application, or an original structure. Keep the borrowed endpoints in the kernel. If a caller retains enough immutable views for memory or cache misses to dominate, first measure an existing Elias–Fano implementation including its directories, rebuilds, payload IDs and lookup latency. No new codec or generic storage interface without that measurement.
