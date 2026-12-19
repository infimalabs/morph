# Finding a parent mean and recovering its three samples

Find every row with rounded parent mean 180 and return all three original bytes. For `(127,129,220)` the first two bytes give 128, then 128 and 220 give 180. [Try three rows without SQLite](#why-the-weights-matter), or start with the [Rust caller](#does-the-smaller-key-pay-for-a-rust-caller). It kept the ordinary clustered key: packing saved pages but needed a shared decoder.

## What SQLite stores

The first data set contains all $256^3=16{,}777{,}216$ distinct triples, the second exactly 1,048,576 of them. Each layout gets the same rows in the same order and the same query, prepared with bound integers. Write $r$ for the three bytes joined into one unsigned integer and $T$ for their parent mean. Both rules [round at each node](coupling.md#build-a-new-value-and-still-be-able-to-take-it-apart).

| Layout | Stored representation | How SQLite delivers the originals |
| --- | --- | --- |
| Packed rank | An integer primary key from 0 through $2^{24}-1$ | Range-scan the ranks allocated to $T$. Decode each matching rank into its three samples. The shared codec occupies 790,020 bytes in this build. |
| Ordinary clustered | An integer primary key $(T\ll24)\mathbin{\vert}r$ | Range-scan all keys with the requested high byte, then mask off that byte to return the three originals. |
| Ordinary covering secondary index | A table with $r$ as its integer primary key, a stored $T$, and an index on $T$ | SQLite already includes the row ID ($r$) in the secondary index. The scan can return every original directly from the index. |
| Ordinary secondary index with row fetch | A table with its own row ID, a stored $r$ and $T$, and an index on $T$ | Search the secondary index and visit the referenced table rows to read $r$. This models records with a separate identity. |

The clustered key is the simplest single-tree competitor that answers this query in one range. The covering index also supports direct searches by the raw triple. The single-tree layouts expend their ordering on queries by the summary. The noncovering layout helps measure the price of fetching the original from another tree. SQLite stores integer keys in its own variable-length representation, so logical key width and on-disk size have different units. [SQL and query checks](../../../examples/packed_rank_sqlite/index_benchmark.cpp) · [Shared rank codec](../../../examples/packed_rank_sqlite/byte_index.hpp) · [SQLite on covering indexes](https://www.sqlite.org/queryplanner.html#covering_indexes)

## Finding one row, counting all rows, recovering every original

All four layouts returned precisely the same 90,927 originals at golden/plastic mean 180 in the full domain. The figures below use the median of three fresh-process medians. Build time is the median of the three complete bulk builds. Recovery includes index lookup, streaming the rows and consuming the original bytes. MiB denotes $2^{20}$ bytes.

| Layout | File (MiB) | Build (s) | First match at 180 (µs; [all four targets](#first-match-at-four-targets)) | Count (ms) | Recover all (ms) | Recovery medians across runs (ms) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Packed rank | 142.73 | 3.55 | 0.242 | 0.925 | 1.720 | 1.708–1.776 |
| Ordinary clustered | 161.10 | 3.66 | 0.563 | 0.941 | 1.703 | 1.643–1.722 |
| Ordinary covering secondary | 359.90 | 5.67 | 0.850 | 0.920 | 1.931 | 1.876–1.949 |
| Ordinary secondary with fetch | 416.31 | 5.23 | 0.860 | 1.088 | 43.058 | 42.670–43.471 |

The ordinary clustered key recovered all matches slightly faster than the packed rank in each full-data run. The packed database saved **18.38 MiB (11.4%)** versus the clustered database. Its shared codec cost 0.753 MiB of runtime tables and took about 0.2 ms to construct. The ordinary rule can compute the two shifts with 2,044 bytes of small tables. The extra row fetch dominates the weakest baseline. The covering index removes that expense and provides a second useful ordering.

### First match at four targets

**Time to the first match favours neither layout.** The column above is one search value of the four that were timed, and it is the packed rank's best. Each cell below is packed / clustered in microseconds, the median of the three runs' medians. A layout leads a cell, in bold, when its quartile range lies wholly below the other's in each of the three runs.

| Population and weights | At 0 | At 32 | At 128 | At 180 |
| --- | ---: | ---: | ---: | ---: |
| Complete, golden/plastic | 0.528 / 0.533 | 0.541 / 0.568 | 0.858 / **0.545** | **0.242** / 0.563 |
| Complete, both one-half | 0.554 / 0.551 | 0.547 / 0.558 | 0.887 / **0.563** | 0.555 / 0.558 |
| One-sixteenth, golden/plastic | 0.537 / 0.540 | **0.549** / 0.823 | 0.840 / 0.845 | 0.827 / 0.835 |
| One-sixteenth, both one-half | 0.543 / 0.506 | 0.568 / 0.545 | 0.822 / 0.823 | **0.577** / 0.841 |

The packed rank led in 3 of the 16 cells, the clustered key in 2, and neither in 11. All 96 run medians of the two layouts fall in three groups: 3 from 0.229 to 0.244 µs, 63 from 0.494 to 0.595 and 30 from 0.792 to 0.912. That is an observation. One reading of it, which nothing here measured: the group a query lands in depends on where its first row sits in the tree, not on the layout. Leads drawn from three clumps are not convincing evidence for either layout.

### Recovering all matches at 180

| Population and weights | Matches at 180 | Packed (ms) | Clustered (ms) | Covering (ms) | With fetch (ms) | Packed (ns/match) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Complete, golden/plastic | 90,927 | 1.720 | 1.703 | 1.931 | 43.058 | 18.91 |
| Complete, both one-half | 87,599 | 1.713 | 1.622 | 1.871 | 36.906 | 19.56 |
| One-sixteenth, golden/plastic | 5,661 | 0.115 | 0.109 | 0.123 | 1.194 | 20.23 |
| One-sixteenth, both one-half | 5,467 | 0.112 | 0.106 | 0.119 | 1.157 | 20.52 |

At 180 the sparse golden/plastic run medians for packed / clustered recovery
were 114.542 / 108.750, 108.375 / 108.708 and 119.000 / 116.875 µs.
The winner changed; the packed and clustered files occupied **8.93 and 10.08 MiB**.
These data support trading a decoder for a smaller ordered key, not choosing a
weight rule for index performance.

The target selectivities were identical across the four layouts and all three runs:

| Population and weights | At 0 | At 32 | At 128 | At 180 |
| --- | ---: | ---: | ---: | ---: |
| Complete, golden/plastic | 8 | 21,199 | 115,006 | 90,927 |
| Complete, both one-half | 1 | 16,513 | 131,071 | 87,599 |
| One-sixteenth, golden/plastic | 1 | 1,342 | 7,237 | 5,661 |
| One-sixteenth, both one-half | 1 | 1,024 | 8,198 | 5,467 |

For a host with this read pattern, begin with a computed parent and an ordinary covering or clustered index. The packed form becomes interesting when preserving the original in a smaller searchable key pays for the decoder and for giving up the original ordering. A real host should include duplicates, payload IDs and its actual update and lookup mix in that decision.

## What changes with duplicate records and a second ordering?

**Try zero extra bytes first.** Given all three bytes, compute the same
key used at insertion and seek it. With primary key `(key,id)`, that
seek returns every occurrence in ID order. For a short half-open raw
range $[l,h)$, repeat the seek for each possible triple in increasing
order. The caller already knows the triple at each hit. Neither a sort
nor a second ordering is necessary.

This costs $h-l$ seeks even when the answer is empty. Compare with
decoding every packed row and sorting the hits. The [native replay](../../../examples/packed_rank_sqlite/index_benchmark.cpp)
uses the [two duplicate fixtures](#does-the-smaller-key-pay-for-a-rust-caller).
Use the [replay function](#reproduce): `run_index --ordered`.
It checks every `(raw,id)` in order against a direct filter before
and after replacing IDs 1 through 64, toggling bits 22 and 0 of each
triple. The writer supplies both old and new triples. The reader
uses only the database and the weight rule, never the source.

Compare those two reads of the packed tree with a separately
maintained `(raw,id)` tree alongside it, and with an ordinary
`(raw,id)` primary key storing the mean. The latter's covering
index on the mean includes both primary-key columns. Each build
and replacement batch includes its transaction. Charge the packed
decoder once to either packed layout; the ordinary one needs just
the two shift tables. The read medians cover 13 complete calls after
warmup, including result construction and any sort, in a read
transaction with prepared statements.

On both fixtures, 16 exact probes beat a scan and sort without
adding a record. At width 8,192, probing lost to scanning. The
skewed fixture shows why a hit count alone cannot price the choice:
after the replacements, widening `[b4b400,b4b500)` to
`[b4b400,b4d400)` in hex returns the same 8,145 records but adds
7,936 fruitless seeks. On the balanced fixture the wider query
returns just six. For frequent wide requests with few matches,
start with the ordinary covering layout. Keeping the packed tree
as well as a raw ordering still costs the 790,020-byte codec here.
These widths are controls, not a universal crossover.

## Why the weights matter

**Which triple did we store at rank 14?** Group all possible triples by parent mean, starting at zero. On the first two groups, `Partition::from_ends(&ends).unwrap().locate(14)` gives the [parent and offset](../../proofs/partition.md#address-bijection-locate-rank). The [codec](../../../examples/packed_rank_sqlite/byte_index.hpp) supplies the order within the group. The [Rust caller](../../../examples/packed_rank_sqlite.rs) uses the same operation one level down, on blocks with a fixed child mean and third byte.

| Weights at insertion | First two ends | Address of 14 | Original bytes |
| --- | --- | --- | --- |
| Golden/plastic | `[8, 55]` | `(1, 6)` | `(1,1,1)` |
| Halves | `[1, 22]` | `(1, 13)` | `(0,3,0)` |

Golden/plastic puts $g=\phi^{-2}$ on the left byte and $p=\rho^{-3}$ on the resulting child. Halves uses $1/2$ both times, rounding ties up. Each triple packs back to 14 under its own rule. **Both triples give parent 1 under both rules.** Save the rule with the index. Even checking the parent twice cannot tell us which decoder to use.

**Now change only the query.** Decode golden/plastic ranks 14, 15, 16: `(1,1,1)`, `(2,1,1)`, `(2,0,1)`. Their parents were `1, 1, 1`. Recompute with halves and get `1, 2, 1`. We still have every byte. We lost the [single range](#can-the-old-index-answer-a-new-question-cheaply) for the ones.

**Can we discard the scan?** Suppose only 14 and 15 are present, or only 14 and 16. Both scans find two old matches and answer yes to “Any matches under halves?” Only the second answers yes to “At least two?” Keep just the yes if that’s the last question.

If we kept the old count, **subtract one if rank 15 was present**. That one membership bit suffices for every subset of these three keys. If we didn’t save the bit, [one probe at 15](../handbook/hosts.md#change-the-counting-window-after-capture) settles it on the same snapshot. Without the old count, two bits can save the new count or, for the same price, the identities of the matches: one bit each for 14 and 16. [Which bit would we drop on a larger scan?](#which-bit-of-the-count-can-we-afford-to-lose)

Run the [three-row walk](../../../examples/packed_rank_sqlite/index_walk.cpp) from the checkout root. It tries both decoders and both queries without SQLite:

```sh
c++ -O2 -std=c++17 examples/packed_rank_sqlite/index_walk.cpp -o /tmp/morph-index-walk
/tmp/morph-index-walk
```

At 180, golden/plastic selects 90,927 triples and halves select 87,599. [Only 4,182 satisfy both](../../../examples/packed_rank_sqlite/index_codec_check.cpp). Within each rule all four layouts answer the same query and recover the same originals. Per-match timings compare the machinery, not which mean a caller should use.

### When does a moving weight change the answer?

For a fixed third byte $c$ and parent weight, find the first and last
children $L,H$ that give the target. The parent is monotone, so there are
no holes. If none qualify, the row never enters. Otherwise `(a,b,c)` hits
at exactly the weights $0\le w\le1$ satisfying

$$
2(L-b)-1 \le 2(a-b)w < 2(H-b)+1.
$$

This is just the preimage of the accepted children under rounding, ties up.
For $a<b$ the closed end is on the right; for $a=b$ the answer is constant.
With the plastic parent and target 180, `(181,180,179)` enters at one half
and `(180,181,179)` leaves **after** one half. Counts on opposite sides
agree, but the identities switch. At the tie both qualify.

Now turn the two weights in opposite directions. Try `(0,1,2)` just
below one half, at one half and just above. The parent reads **1, 2, 1**.
At the tie the child still rounds up to 1 and the parent rounds up to 2.
Immediately after, the child drops to 0. Even if you only want the ones,
looking on both sides misses the break.

Here $h=R(b+w(a-b))$ and $y=R(c+(1-w)(h-c))$, with half ties up.
One *visit* is one connected stretch of $y=t$, even a single point.
`(181,179,179)` visits 180 on $[1/4,1/2]\cup\{3/4\}$. Both endpoints
of the sweep say no. A feed owes **two insertions and two withdrawals**.
To [resume at the isolated hit](../../../examples/packed_rank_sqlite/index_codec_check.cpp),
keep the next event (withdraw *after* $3/4$), not just the weight.

### How many readings catch every visit?

**18,374, if you choose where to look.** Equally spaced readings need
a 79-digit number of steps. Each reading returns all matching identities
at one exact weight on the same snapshot. The caller wants to witness
each visit, not infer it from the model.

| Target 180 | All byte triples | One-sixteenth fixture |
| --- | ---: | ---: |
| Visits across rows | 10,341,900 | 646,546 |
| Visits lasting just one point | 53,349 | 3,320 |
| Distinct weights those points force | 8,747 | 1,170 |
| Fewest readings to see every visit | 18,374 | 4,841 |
| Fewest to see every visit, every gap and both endpoints | 18,553 | 6,876 |

The first schedule works for any subset. The smaller one uses knowledge
of which triples occur. Seeing the gaps too gives each row's sequence of
changes, but need not give their times or how different rows interleave.

**Why a finer grid can still miss.** For $1\le m\le179$ take
$(179-m,179,180)$. At $w=1-1/(2m)$ the child rounds up to $180-m$,
bringing the parent exactly to $179.5$. Just before, it falls short.
Just after, the child drops by one. Even the case $m=3$ defeats every
binary subdivision: none lands on $5/6$.

On a grid $i/N$ each reduced denominator must divide $N$. The
[sweep replay](../../../examples/packed_rank_sqlite/index_sweep.cpp) finds exactly
$2,4,\ldots,358$ among these point visits **on both populations**.
Their least common multiple suffices. Every change is a half tie at one
of the two roundings, with denominator at most $2\cdot255=510$. Different
such fractions are at least $1/510^2$ apart, so this grid already catches
every visit with positive length.

<details>
<summary>Which exact weights are unavoidable on the full domain?</summary>

Take a reduced $p/(2m)$ strictly inside the dial. It is forced exactly
when $m\le179$ and $p\ge2m-151$. A witness is
$(179-m,179,180+m-(p+1)/2)$: at the tie the child is $m$ below the third
byte and the parent rounds up from $179.5$.

An isolated hit needs a child jump and a parent half tie together:
inside a constant-child stretch the parent before rounding is affine.
Both ties round up, so the point is a peak. At it $d=|a-b|$ and
$e=|h-c|$ must each be at least $m$ to support the reduced denominator.
For a rising child the parent must fall after the tie, so $h>c$ and
$a-180=(1-w)d+we-1$, giving $m\le76$. For a falling child $h<c$ and
$180-a=(1-w)d+we+1$, giving $m\le179$. Then
$255\ge c=179.5+(1-w)e\ge179.5+m-p/2$, the stated limit on $p$.
For $m\le76$ it holds automatically.

</details>

**How to place the readings.** Number each possible tie and each open
stretch between ties separately, including zero and one. Use the mediant
$(p+r)/(q+s)$ inside a stretch bounded by $p/q,r/s$. A visit is now a
closed interval of piece numbers. For each last piece keep only the
latest start: hitting that shortest interval hits the rest ending there.

Read the last piece of the earliest-ending visit still unseen. Repeat.
Each visit forcing a new reading starts after the preceding choice.
These disjoint visits prove that one fewer reading cannot work. To see
absences too, put the gaps and the two required endpoints on the same list.

### What if we need the changes themselves?

Start with the rows where $b=t$. Toggle identities in order of weight,
first *at* the tie, then *after*. On the sparse fixture this takes
1,284,900 changes at 180. In 6,287 of 37,768 nonempty batches the count
doesn't change. A reader resuming inside a batch also needs to know which
identities it already delivered.

For one snapshot just round twice. For all targets together, walk the
$|a-b|+1$ constant-child stretches once: crossing a parent half-integer
removes one identity from one answer and adds it to the next. Check the
tie separately at each child jump. This also keeps the small case cheap:
with $|a-b|=1$ there is only one jump to check.

For **one target over the whole sweep**, four quadratic inequalities find
the changes without walking all those stretches. The replay checks the
ordered changes against the walk for every byte triple and target, up to
translation: subtracting the smallest byte from all three and the target
leaves the weights unchanged. The most visits to 180 are **30** for
`(10,208,255)`. Across all targets the maximum is **32**: `(255,111,0)`
visits 112 for the last time at just $65/288$.

<details>
<summary>How to skip stretches without skipping a tie</summary>

Take $d=|a-b|>0$, $s=\operatorname{sign}(a-b)$ and $B=s(b-c)$.
On stretch $k$ the child is $b+sk$. The signed displacement of the
unrounded parent from $c$ is $(1-w)(B+k)$. At the child cut
$w=(2k+1)/(2d)$ its values before and after, multiplied by $2d$, are

$$
(2d-2k-1)(B+k),\qquad (2d-2k-1)(B+k+1).
$$

For each target boundary $q=2s(t-c)\pm1$, find the cuts where each
expression reaches $qd$ or higher. Each set is one integer interval
or empty by concavity. The higher child owns the tie. On that side count
equality for $s>0$; on the other side take the one-sided limit (equality
counts on the left for $q>0$, on the right for $q<0$).

Where the intervals disagree the jump crosses the boundary. Shift the
second interval by one to compare the two ends of each stretch instead,
including the dial endpoints. Each disagreement now gives an affine
crossing at $w=1-q/(2(B+k))$. For $d=0$ only the affine test remains.
After finding the intervals the work before sorting is proportional to
the changes emitted. These are arithmetic and observation counts, not
prices for fetching rows or delivering notifications.

</details>

### Can the old index answer a new question cheaply?

**For 5,771 matches, the old index can trade 20,107 exact ranges for
114 wider ones without moving any keys.** Keep the golden/plastic decoder.
Make the first mix, last mix or both equal-weight instead. The
[full-domain check](../../../examples/packed_rank_sqlite/index_codec_check.cpp) counts
maximal runs of hits at 180 in each **old** order, before sampling any rows.

| Changed to halves | Hits | Packed runs | Clustered runs |
| --- | ---: | ---: | ---: |
| Neither | 90,927 | 1 | 1 |
| Last only | 85,005 | 152 | 31,956 |
| First only | 92,402 | 20,107 | 49,066 |
| Both | 87,599 | 22,125 | 39,230 |

The packed order groups a fixed old child $m$ and third byte $c$ together.
A new last mix accepts or rejects the entire block. A new first mix can
split even adjacent ranks: `(185,177,180)` and `(186,177,180)` both gave
180, but the new children are 181 and 182, giving 180 and 181.

**Why the gaps are short.** Within a block the difference $d=a-b$ advances
by one. Write $R(x)=\\lfloor x+1/2\\rfloor$. Since $m=b+R(gd)$, changing
the first weight from $g$ to $w$ gives $h(d)=m+R(wd)-R(gd)$. For fixed $c$
the final mix is monotone, so a target accepts an interval of child values.
If a fraction $p/q$ lies between the two weights, endpoints included, at
most $q-1$ consecutive misses can separate hits **in that block**.

For $0\\le g\\le p/q\\le w\\le1$, advancing $q$ steps raises $R(wd)$ by
at least $p$ and $R(gd)$ by at most $p$. Each residue class therefore
sees nondecreasing $h$. Single steps change $h$ by at most one, so a gap
stays entirely above or entirely below the accepted interval. A gap of
length $q$ would put every residue above (no later hit) or below (no earlier
hit). Reverse the inequalities for a decrease. At $w=1/2$ every internal
miss is isolated. At $w=1/3$ the pairs `(200,168)`, `(200,167)`, `(201,167)`,
`(202,167)` with $m=c=180$ really give `180,179,179,180`.

The [planner](../../../examples/packed_rank_sqlite/changed_query.hpp) enumerates
$(h,c)$ giving the target, then byte pairs with sum $2h-1$ or $2h$.
For halves it need only sort the first-to-last spans of hit blocks, then
join across at most one missing key between blocks. The checker compares
that shortcut with a direct walk for every target. At 180, joining 15,077
gaps leaves 5,030 ranges covering 107,479 possible keys. On the one-sixteenth
fixture that means reading 6,727 stored rows instead of 5,771. Apply the
new predicate after decoding: the extra 956 rows must not reach the caller.

Run `run_index --changed` [as below](#reproduce). Changing just the
first mix gives these counts on the one-sixteenth fixture:

| Route to 180 | Starts | Key span total | Rows read |
| --- | ---: | ---: | ---: |
| Exact runs | 20,107 | 92,402 | 5,771 |
| Bridge one key | 5,030 | 107,479 | 6,727 |
| Bridge up to 128 | 4,750 | 129,407 | 8,102 |
| Bridge up to 512 | 114 | 1,728,708 | 108,062 |
| First to last hit | 1 | 2,370,949 | 148,184 |
| Second clustered table | 1 | 16,777,216 | 5,771 |

The replay times these routes and the [two-pair choice](#how-far-should-one-scan-before-starting-again)
in the same file, with one warmup and 13 interleaved calls per route.
Each call plans afresh, reads and decodes, filtering every inexact scan.
Outside the timer, it sorts and compares every answer with a direct filter.
The second table puts the new parent above the raw bytes, so its span
includes every possible low word.

If a start costs $s$ and each extra row costs $r$, bridge a gap containing
$n$ rows when $nr<s$, assuming equal filtering cost elsewhere. This planner
knows key distances, not occupancy. Prefer exact ranges when even one
nonmatch is forbidden.

**When does another ordering pay?** Let $B$ be the time to read, decode,
sort and commit the extra table. Price its extra bytes over the whole
retention period at $H$ in the same units. If a lookup saves $D>0$ per
call, the first strict saving comes at $\lfloor(B+H)/D\rfloor+1$ calls.
At equality keep scanning; for $D\le0$ there is no payback.

The replay reports that count against both the lowest fixed median
**in hindsight** and the measured two-pair median. It tries free space
and an illustrative charge of one nanosecond per retained byte. Substitute
the host's price and expected number of uncached calls at comparable cost.
A few fast warm reads cannot predict demand or settle a near tie. On
immutable rows, caching just this answer takes 5,771 raw words instead of
a second table. No update or payload costs are included.

### How far should one scan before starting again?

**A range read can both return answers and price the next gap.** With the
first mix changed, run `run_index --probe`. It gives the same
one-sixteenth population to SQLite in memory and in a temporary file.
The reader gets no storage label. Compare a single enclosing range and
fixed limits of 1, 128 and 512 missing keys with this two-pair choice:

1. Start with the one-key plan. Near the quarter and three-quarter marks,
   read 16 ranges separately and the adjacent 16 as one span. Swap sides
   at the second mark. Keep the answers. With at most 64 ranges, skip
   sampling and use the original plan.
2. Total each method's elapsed time $t$, range starts $A$ and possible keys
   $K$. Solve the two equations $t=sA+bK$. Here $b$ prices a **key position**,
   folding in local occupancy, decoding and filtering. Crossing $g$ missing
   positions saves one start, so join when $bg\le s$. The single misses are
   already joined. Keep that plan if the wide reads cover no more keys per
   start or the fitted start price is nonpositive. For a positive start
   price but nonpositive key price, join across every gap.
3. Apply the limit separately to the three untouched stretches. Never read
   across a sampled group again. Every read filters by the new parent.
   This answers a set query; it does not promise key order.

The counts and cutoff printed alongside the median time belong to that
same call. Each call pays for fresh planning, the reads, any measurement
and the final filter. As above, checking the full answer is outside the
timer. A file here is warm, not a test of disk latency. Skew or noise
can make the sampled prices poor guides to the remaining gaps.

At 180 there are thousands of ranges to spend the estimate on. Try 16
before paying for it on a short query: the sampled groups already cost
34 starts, even if one wider scan would have sufficed. At 0 there is no
sampling. Prefer a known good fixed limit when it does as well. The probe
locations, group size and number of pairs are choices, not learned defaults.

### When is the next answer already in hand?

**Ask for 179 and 181, then 180. The last answer needs no read.**
Keep the first mix at halves on one unchanged snapshot. Ask for each
target at most once, in any order, accepting the original triples in
any order. Keep the rejects of each enclosing scan in buckets by their
actual new parent. Hand over the requested bucket and release it.

By contrast, after asking only for 180, we hold 5,674 of 181's 5,684
matches. One extension reads 4,272 more rows to get the other ten.
Another table identical throughout the first scan could omit all ten.
Keep **where you looked**, even for a scan that found nothing.

Let $[L_t,H_t)$ enclose the possible hits for $t$ in old key order.
At fixed third byte the old child orders pairs, breaking ties by their
difference. This order doesn't depend on the third byte: the old parent
is nondecreasing in the child and ties favor the smaller child. Find
the first and last pair for each new child once, then try only those
extremes with each third byte. The full-domain check verifies all 256
intervals and $L_t<L_{t+1}<H_t<H_{t+1}$ here.

For a new request clip the left end up to the nearest answered lower
target's $H$, the right end down to the nearest answered higher target's
$L$. Those neighbors cover every previously read prefix and suffix;
no prior scan can leave an interior hole. Read the remainder if positive.
Now every possible match has been visited exactly once. Mark the target
answered. Its bucket can never receive another row.

Run `run_index --reuse` for cumulative starts, rows, time and peak
pending rows **between calls**, checking each answer against a direct
filter. The two-pair reader plans afresh. Both enclosing readers pay to
plan all endpoints once. Eager grouping reads everything on call one.
Times include allocation through delivery, excluding verification and
release of answers. Compare prefixes, not a constant saving per call:

* From 180 through 187, keeping rejects reads 175,823 rows rather than
  1,143,412 with discard. On a single call it saves nothing.
* Eight spread-out requests have disjoint intervals. Both read 844,669
  rows; keeping leaves 811,919 waiting for no saving. Prefer discard or
  independent probes there. If all targets are certain, consider the
  simpler eager pass; it delays the first answer.

Charge pending storage for as long as it waits. This is neither a durable
second index nor a cache of delivered answers. Eviction or a new snapshot
invalidates the coverage claim unless the affected evidence is repaired.

**How much must wait?** For this enclosing rule, after answering a set
$S$ the pending count is the population of the union of its intervals
minus all delivered hits. The [checker](../../../examples/packed_rank_sqlite/index_codec_check.cpp)
certifies both extremes over complete request orders:

| Peak pending | Least | Greatest |
| --- | ---: | ---: |
| Stored rows on this fixture | 92,399 | 1,006,836 |
| Key positions before sampling | 1,477,815 | 16,109,718 |

Ascending attains the minima. For a lower bound consider the first request
in 113–170 (125–170 for positions). Every other hit in that band inside
its interval must still be waiting. The minimum over those possible first
requests meets the ascending peak. For the maximum let $D_i$ be the most
pending for a set whose largest target is $i$. Start with its interval's
population minus its hits. For each $j<i$ also try $D_j$ plus the
population of $[\max(H_j,L_i),H_i)$ minus the hits for $i$. Only the
previous rightmost endpoint matters. Every such set can start an order.

**How much of that must we remember?** After 179 and 181, the information
needed for 180 alone is **one bit** for existence, **17 bits** for a count
and **92,402 bits** for the original triples. These are worst-case fixed
widths, not sizes of the replay's vectors. Fix the requested targets and
their enclosing scans. Allow any subset of keys, no rereads and no side
information such as a known population or page counts.

For each unasked target let $n$ of its possible matches lie in covered
ranges and $u$ outside. If $p$ of those $n$ positions are occupied:

* To name the triples, keep the occupancy bitmap in known key order.
  All $2^n$ subsets differ as answers when the unread ranges are empty.
* To count, keep $p$: there are $n+1$ possibilities. Even a single
  yes/no question “at least $K$?” needs all of them if the caller
  chooses $K$ **later**. Ask for the larger of two candidate counts.
* With $K$ fixed **beforehand**, keep only the deficit $d(p)$, the value
  of $K-p$ clipped to $[0,u+1]$. Zero means yes; $u+1$ means impossible.
  Existence is $K=1$. After scanning more positions, subtract the new
  hits and clip again with the smaller $u$. Exactly $d(0)-d(n)+1$
  states suffice and are necessary: every intermediate deficit occurs,
  and filling just the smaller of two deficits separates their answers.
  After 180 the fixture already settles existence for 181, but “at least
  5,684?” still needs ten hits. An empty extension would instead give no.

Multiply the state counts across targets: their positions are disjoint
and independently occupiable without changing any answer already given.
Number the combinations and round up the base-two logarithm **once**.
The replay keeps 32-bit words; pending counts exclude slack and metadata.

### Which bit of the count can we afford to lose?

After 179 and 181 the scans have covered all 92,402 possible matches
for 180. There are 5,771 in the fixture. Save the high 16 bits of the
17-bit count. Now ask **“at least 5,771?”** Remove one hit and both
earlier answers and the saved bits stay the same. If the snapshot is
gone, we can't tell. If it stays, the last position we check could be
the one that decides.

Keep the **low** 16 bits instead and we can answer yes immediately:
the count is either 5,771 or 71,307. Now “at least 5,772?” is open.
But no question costs more than 26,867 probes. Here one probe tells
only whether one chosen key is present, on the same immutable snapshot.
As before, allow arbitrary subsets and no other information.

| Saved before choosing $K$ | Most thresholds left open by one saved value | Most probes to answer one |
| --- | ---: | ---: |
| High 16 bits | 1 | 92,402 |
| Low 16 bits | 65,536 | 26,867 |
| Count among the first 65,535 positions | 26,867 | 26,867 |
| All 17 bits | 0 | 0 |

**Where the price comes from.** Suppose we save only a label of the
total count. The open thresholds run from one above the smallest count
with that label through the largest. For an open $K$, let $i<K\le j$
be the two neighboring possibilities bracketing it. On $n$ positions
the exact worst price is

$$
n+1-(j-i).
$$

After that many probes the remaining uncertainty in the count has
width at most $j-i-1$, too narrow to straddle $K$ with this label.
One probe earlier, even if we choose positions adaptively, we could
have seen exactly $i$ hits. The remaining $j-i$ positions could be
all empty or all full. This is why **one** unanswered question can
cost the whole scan.

The closest pair sharing any label sets the worst price. With $B$
labels and $B\le n$, two of the first $B+1$ counts must share one.
Saving the remainder modulo $B$ attains the widest possible minimum
gap, $B$. It's the only optimum up to renaming: every window of $B$
successive counts must use every label, so the entering count must
reuse the departing label. With $B>n$ just keep the count.

**A choice between the extremes.** Here, for any $1\le u\le65{,}536$,
we can leave at most $u$ thresholds open and pay at most $92{,}403-u$
probes. No count label can improve both: the closest pair is no farther
apart than the widest span. Group counts by remainder modulo $u$.
Within each group give successive pairs a label each and any leftover
count its own. If every group has at least two counts, this uses at
most two labels per three counts (the worst group has three). Otherwise
each group uses just one label. Either way the labels fit in 16 bits.
At $u=30{,}801$ every group has three counts. We really need 61,602
labels there: to meet both bounds only counts exactly $u$ apart can
share one, so each group needs two.

If we can choose **which positions to count**, the prefix in the table
leaves fewer questions open than the low bits at the same worst price.
Probe the remaining 26,867 positions and add. No shorter common list
of probes suffices: with identical replies the untouched positions
would still admit more than 65,536 different counts to distinguish.
The [codec check](../../../examples/packed_rank_sqlite/index_codec_check.cpp)
tries every possible set of counts behind a label on six positions and
every adaptive choice of the next probe. These are presence questions,
not SQLite page reads. If 16 and 17 bits cost the same storage word,
keep the full count.

## What was measured

Three fresh native processes each built all layouts anew on one Apple M4 Pro with 24 GiB RAM, macOS 26.6.2, Apple LLVM 21.0.0 and SQLite 3.51.0. Each layout used its own temporary database, 4 KiB pages, a 32 MiB SQLite page-cache target, memory mapping disabled, DELETE journaling and FULL synchronous commits. Build time includes fresh table creation, computing the summary or rank for every row, sorting the primary keys for both clustered layouts, bulk insertion, constructing secondary indexes where required, and committing. It excludes common input generation, database open/configuration, and shared codec initialization, which is reported separately. Indexes on the ordinary tables are built after loading rows in ascending raw-triple order. Data sizes are committed database file sizes before deletion. Build times represent these bulk loads. Sorting workspace, transient journals, and operating-system caches are outside the file-size measure.

The complete 24-bit population also has an implicit mathematical representation: every legal input exists. A caller with that guarantee could enumerate the appropriate rank range without storing a database. We materialized every row to compare identical SQLite operations on the original example, then repeated the study on an incomplete set. The latter selects the raw triples for which $((2654435761\,r)\bmod 2^{24})<2^{20}$. This bijective multiplier gives an exact, reproducible one-sixteenth subset. Neither data set includes duplicates, payload columns or update traffic.

**First match** is a bounded indexed existence query with `LIMIT 1`.
**Count** uses `COUNT(*)` over the matching interval. **Recover all** streams
the original triples through SQLite's C API and accumulates count, sum and
sum of squares in process, with no formatting or transport. Before timing,
each recovered vector is sorted and compared element by element with the
direct filter. The recorded recovery plans agreed across populations, weights
and processes:

| Layout | SQLite recovery plan |
| --- | --- |
| Packed rank and ordinary clustered | `SEARCH records USING INTEGER PRIMARY KEY (rowid>? AND rowid<?)` |
| Ordinary covering secondary | `SEARCH records USING COVERING INDEX by_mean (t=?)` |
| Ordinary secondary with fetch | `SEARCH records USING INDEX by_mean (t=?)` |

Each process shuffles the four layouts, four targets and three operations
in reproducible order. One warmup and thirteen measured passes use open read
transactions. A first-match block repeats the query 256 times; count and
recovery use 64 repetitions when fewer than 256 rows match and one otherwise.
Reads are warm with OS caching intact; a larger-than-cache table or different
output order can change the comparison. The packed decoder keeps the current
coarse block across neighboring keys and handles gaps in sparse data.

## Reproduce

From the checkout root on a POSIX host with a C++17 compiler and SQLite
development headers, run the smoke check. It uses the same four layouts on
4,096 rows with three measured passes.

~~~sh
run_index() (
    work=$(mktemp -d "${TMPDIR:-/tmp}/morph-index.XXXXXX") || exit
    trap 'rm -rf "$work"' EXIT
    c++ -O3 -DNDEBUG -std=c++17 examples/packed_rank_sqlite/index_benchmark.cpp -lsqlite3 -o "$work/index" &&
        "$work/index" "$@"
)
run_index --smoke
~~~

For the full measurement, call the function above without `--smoke`. It measures
all four population and weight combinations and removes each temporary database
after its study; allow about 2 GiB of temporary storage. The JSON reports the
25th, 50th and 75th percentiles in microseconds. The tables retain historical
summaries, not the result of this run.

~~~sh
run_index > morph-index-run.json
~~~

Run the exact codec and sweep checks separately from the benchmark:

~~~sh
(
    work=$(mktemp -d "${TMPDIR:-/tmp}/morph-index.XXXXXX") || exit
    trap 'rm -rf "$work"' EXIT
    c++ -O3 -std=c++17 examples/packed_rank_sqlite/index_codec_check.cpp -o "$work/codec-check" &&
        "$work/codec-check" &&
        c++ -O3 -std=c++17 examples/packed_rank_sqlite/index_sweep.cpp -o "$work/sweep" &&
        "$work/sweep"
)
~~~

To compute the sweep's least common multiple with Python 3.9 or newer:

~~~sh
python3 -c 'import math; print(math.lcm(*range(2,359,2)))'
~~~

[Rounding two measurements to bytes](coupling.md#what-rounding-hides-in-neighboring-bytes)

## Does the smaller key pay for a Rust caller?

Run `cargo run --locked --offline --release --example packed_rank_sqlite` with
the `sqlite3` CLI on `PATH`. This caller uses the historical key order: parent
mean, child-minus-third, then first-minus-second. It uses `Partition` to locate
the pair block and keep the within-block offset. A range of packed keys and
a range of ordinary clustered keys return the same original records, but
do not necessarily return them in the same raw order.

Each fixture starts with 8,192 triples. The balanced fixture uses
$(529229i+17)\bmod 2^{24}$ for $0\le i<8192$; the skewed fixture keeps only
that word's high byte and places it after the constant bytes `(180, 180)`.
Each appends 16 duplicates (rows at indices $73j$, $0\le j<16$) and the four
boundary or historical controls `000000`, `ffffff`, `7f81dc`, `b4b4b4`.
Both layouts use one `WITHOUT ROWID` primary key `(key,id)`, 4 KiB pages,
DELETE journaling, FULL synchronization, and one insertion transaction in
fixture order. The caller checks both ends of all 65,536 pair blocks and 256
parent ranges, rejects the final sentinel, verifies all 256 SQL ranges
against decoded `(mean,raw,id)` records, and checks that an exact key seek
returns all duplicate IDs. Both query plans use the same primary key without
a temporary sort.

One local release run, 8,212 records per layout:

| Fixture | Key | Page bytes | Encode (µs) | Insert batch (ms) | Read batch (ms) |
| --- | --- | ---: | ---: | ---: | ---: |
| Balanced | Clustered | 118,784 | 9 | 23.67 | 4.35 |
| Balanced | Packed | 110,592 | 79 | 14.16 | 4.40 |
| Skewed | Clustered | 135,168 | 7 | 14.45 | 4.52 |
| Skewed | Packed | 110,592 | 14 | 14.62 | 6.58 |

Encoding fills a key vector before building any SQL. The read batch asks for
means 0, 128, 180, and 255 32 times and decodes every result. The insert and
read clocks include the CLI boundary; neither isolates single-query latency.
The packed caller used 788,560 extra bytes of codec data including its table
headers; common shift tables used 4,088 bytes. Setup of the full codec was
277 µs and is not included in encoding.

**Decision:** keep the clustered key for a small caller serving summary ranges
and duplicate-preserving exact lookups. Packing saved two pages on the balanced
fixture and six on the skewed fixture, but needs a shared decoder. The skewed
read batch changed winner on a repeat (packed 3.24 ms, clustered 4.18 ms),
so these runs do not establish a latency advantage for either layout.
Reconsider when a caller can amortize the codec over larger measured storage
savings and does not need ordered raw ranges.
