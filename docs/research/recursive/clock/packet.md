# A packet with a deadline instead of a symbol count

A sender has eight bits and a wire with distinguishable labels of unequal duration. Its deadline must leave enough **complete words**, not merely enough ticks at the asymptotic bit rate. Two golden alphabets with the same growth factor need not have the same first adequate deadline.

An elapsed duration says when the word ends, not which labels filled it. The [renewal counts](../renewal.md) give the number of completions. The [encoder and decoder](../../../../examples/clock_packet.rs) put those completions in label order and exchange the payload’s integer rank.

## Try it

```sh
cargo run --offline --release --example clock_packet -- 8 65
cargo run --offline --release --example clock_packet -- --decode plastic 8 AABABABBB
cargo run --offline --release --example clock_packet -- --bytes examples/support/snapshot/field-records.txt
```

```sh replay
(
  dir=$(mktemp -d) || exit
  trap 'rm -rf "$dir"' EXIT
  cargo run --offline --release --example coder -- pack mix:70 examples/support/snapshot/field-records.txt > "$dir/frame" &&
    cargo run --offline --release --example clock_packet -- --bytes "$dir/frame"
)
```

```sh
cargo test --offline --example clock_packet
```

Golden has label durations `(1,2)`, plastic `(2,3)` and golden-block `(2,2,3)`. Each row names its clock, minimum deadline, complete words, unused words, emitted labels and decoded rank:

```text run=1 from="golden:"
golden: 13 ticks, 377 words, 121 unused; AAABAABABA -> 65
plastic: 23 ticks, 265 words, 9 unused; AABABABBB -> 65
golden-block: 14 ticks, 378 words, 122 unused; ABABAAA -> 65
```

The independent-bit control sends each bit in its own shortest fixed-duration frame: `AA` or `B` on golden (two ticks), `AB` or `BA` on plastic (five), `A` or `B` on golden-block (two). Sharing a deadline over the entire byte amortizes those boundaries.

Send the text, then the same text [packed by the arithmetic coder](../coder.md), through the golden → plastic → golden-block round trip. The packed replay runs only if packing succeeds. Changing a byte can change its label count but not its deadline. Packing first reduces the number of deadlines. These are modeled ticks, not disk bytes or CPU cycles. An unrestricted binary wire takes only eight ticks per byte.

```text run=3 from="143780 bytes;"
143780 bytes; A/B/C are distinct labels of known duration
golden: 1423697 labels, 1869140 ticks; independent bits 2300480 ticks
plastic: 1406072 labels, 3306940 ticks; independent bits 5751200 ticks
golden-block: 893212 labels, 2012920 ticks; independent bits 2300480 ticks
```

```text run=4 from="71490 bytes;"
71490 bytes; A/B/C are distinct labels of known duration
golden: 702938 labels, 929370 ticks; independent bits 1143840 ticks
plastic: 681865 labels, 1644270 ticks; independent bits 2859600 ticks
golden-block: 464413 labels, 1000860 ticks; independent bits 1143840 ticks
```

## Why it works

For costs $d_i>0$, let $C(0)=1$, $C(t<0)=0$ and $C(t)=\sum_i C(t-d_i)$ for $t>0$. At a frame with $t$ ticks left, the words beginning with label $i$ make a consecutive lexicographic block of exactly $C(t-d_i)$ words. Removing that label is a bijection onto the completions. The ordered child counts therefore partition the ranks $[0,C(t))$, even when a branch has zero completions. Select a block and subtract its starting rank to encode; add the same start to decode. Each step decreases $t$, terminating at the unique empty suffix of rank zero. Induction proves exact inverses between complete words and ranks. Restricting to ranks below $2^b$ gives the payload code; the other complete words must be refused. The first $T$ with $C(T)\ge 2^b$ is the minimum exact deadline by counting, **not** by assuming counts increase at every tick. Zero bits need only the empty frame.

**Where the Rust core helped.** [`Partition::prefix_len`](../../../../src/partition.rs) counts how many ordered interior cuts the rank passes. A zero-width child is skipped at equality. At 64 bits the exclusive end $2^{64}$ is not a `u64`, although **every payload is**. Only store interior cuts that fit: no `u64` rank can pass a larger cut. The last reachable child then has an implicit upper end. Do not saturate a cut to `u64::MAX`: equality would wrongly skip it. The count table uses `u128`; before the first adequate row each predecessor is below $2^{64}$ and at most three are added. The same recurrence determines the full-width deadlines. Space and setup are $O(T)$ for these fixed alphabets; encoding and decoding take linear time in emitted labels, not in codebook size.

**Where the core must not decide.** The exact next-label probability under uniformly chosen complete words is $C(t-d_i)/C(t)$. At three plastic ticks only B can finish, so A has probability **zero**. Quantizing the stationary plastic split via `CubicStep`, `split::shares` and `Weights::ends(1)` gives the one available unit to **A**. That law maximizes asymptotic capacity; it is wrong at this deadline. The [direct lexicographic walk](../../../../examples/clock_packet/tests.rs) checks every complete word, including the unused tail, on every frame up to eight payload bits. Separate tests exercise truncated words, `u64::MAX`, and a complete word above the full-width payload space.

**What is not transmitted.** Both ends must agree on clock, label order, payload width, start and framing. Elapsed time alone is identical for every payload. Distinct equal-cost labels must remain distinguishable. Replacing golden `AA` with `B` can turn one valid word into another of exactly the same duration: this is not an integrity code. Nor is there a bijection between the *whole* golden and plastic books in the byte comparison. Only the shared 256 payloads make the round trip.

This is [Cover's enumerative source encoding](https://ieeexplore.ieee.org/document/1054929) specialized to the discrete noiseless duration channel in [Shannon, Part I §1](https://academicweb.nd.edu/~powers/ame.20231/shannon1948a.pdf). The new result here is an executable finite-frame comparison and an application of the existing integer cut interface, not a new coding theorem.

One lost label can be put back, at a stated cost: see [one lost label on a clock with a deadline](repair.md).

## What can a marked return center see?

Run `cargo run --offline --example clock_packet -- --twist`. Replace the two labels by directed loops of lengths $a,b$ sharing a junction. Make two copies of every vertex, called sheets 0 and 1. On one chosen loop the last edge leads to the *other* junction. Each realized word moves **one token along one edge per tick**. Forget the sheet and every path is exactly its original clock path; the growing quantity is the number of possible complete words, not the token supply.

Start at junction 0. At tick $t$ count only completed words, excluding tokens in transit. Let $S$ be the sum of the two return counts and $D$ the count at junction 0 minus the count at junction 1. With $S_0=D_0=1$ and negative indices zero, peeling off the last route gives

$$S_t=S_{t-a}+S_{t-b},\qquad D_t=\sigma_a D_{t-a}+\sigma_b D_{t-b},$$

where $\sigma=-1$ on a sheet exchange and $+1$ otherwise. The marked counts are $(S_t+D_t)/2$ and $(S_t-D_t)/2$. The same aggregate law $1=g^{-a}+g^{-b}$ gives golden for $(1,2)$, plastic for $(2,3)$ and supergolden for $(1,3)$. These are three route choices, not three measured frequencies in one trajectory.

**Eight centers, two histories.** The plastic base has four vertices: one junction, one short-route interior and two long-route interiors. Its two sheets give eight centers. Exactly two words return at beat six: `AAA` (three short trips) and `BB` (two long ones). Swap sheets on the short return: `AAA` finishes at junction 1 and `BB` at junction 0. With no twist both end at 0. If a complete word of this duration is chosen uniformly, the local occupancy at junction 1 is **1/2**; on either realized path it is zero or one. No many-particle exclusion law or interference is assumed.

Two controls distinguish information from labeling. Move the exchange from return to departure: this only renames the two sheets at the interior vertices of that loop; junction reads do not change. Instead exchange on the **long** plastic return: then junction sheet equals elapsed tick parity, since the short trip takes two ticks and the long trip three. That wiring connects both sheets, but at a known deadline its local return mark reveals nothing about the word.
In that long-return control $D_t=(-1)^tS_t$: its magnitude grows at the same rate as the aggregate, despite carrying no extra word information.

### How long was one token at each center?

On the eight-center plastic clock, twist the **short return** and sample the occupied site just before each beat. A completed trip contributes its departure junction and its interior sites, not the junction it lands on. Starting on sheet zero, `AABB` and `ABAB` both finish on sheet zero after ten beats. Yet the sheet-zero junction is occupied for **3/10** of the first path and **2/10** of the second. These are time fractions on individual paths, not probabilities over possible words. An empty path has zero counts and no time fraction.

There is no need to replay individual beats to recover all eight counts. Of $A$ short departures, $\lceil A/2\rceil$ leave the initial sheet and $\lfloor A/2\rfloor$ leave the other; call the counts on sheets zero and one $a_0,a_1$. Of $B$ long departures, tally just $j$ leaving sheet zero. In vertex order (junction, short interior, first and second long interiors), the pairs of dwell counts are
$$ (a_0+j,a_1+B-j),\quad (a_0,a_1),\quad (j,B-j),\quad (j,B-j). $$
Their sum is $2A+3B$. The final sheet flips exactly when $A$ is odd.

For fixed $A,B$ and known starting sheet, if $A>0$ the summary needs exactly $B+1$ distinguishable values: take any split of the long trips, put the first group before the first short trip and the rest immediately after it, then finish the remaining short trips. This realizes every $j=0,\ldots,B$, and a single long-interior dwell count distinguishes them. Thus “one counter” is not “one bit”: a fixed-width code needs $\lceil\log_2(B+1)\rceil$ bits. With no flips, the initial sheet already determines $j$. The `--twist` command above prints both ten-beat paths; `cargo test --locked --offline --example clock_packet one_extra_departure` checks every word through eight choices from either sheet.
