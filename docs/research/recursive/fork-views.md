# Give each worker a subsequence; keep the way back

A worker's **share of the observations** is not an address for any observation. The [Rust example](../../../examples/fork_views.rs) forks input bytes into ASCII vowels, other ASCII letters, ASCII whitespace and everything else. Each worker marks whether its byte repeats its immediate **local** predecessor. The collector accepts the streams in order `3,1,0,2` and reconstructs the original bytes and their annotations. No worker needs a root offset or another worker's history.

```sh
cargo run --locked --offline --release --example fork_views -- examples/support/routing.txt
```

```sh replay
(
  dir=$(mktemp -d) || exit
  trap 'rm -rf "$dir"' EXIT
  cargo run --locked --offline --release --example coder -- pack mix:70 examples/support/routing.txt > "$dir/frame" &&
    cargo run --locked --offline --release --example fork_views -- "$dir/frame"
)
```

The [synthetic input](../../../examples/support/routing.txt) exercises all four leaves. The packed replay routes the [binary frame](coder.md) without unpacking it, and runs only if packing succeeds. Pass a path to route your own bytes; without a path the program prints its usage, and for an unreadable file it reports the path and stops.

The first fork separates letters from other bytes. Within those two streams, test for vowels and whitespace respectively. Each fork keeps the order it received.

## What travels in each direction

At one fork retain its routing bits $b_0,\ldots,b_{n-1}$ **in its input order**. For branch $s$, let $R_s(t)=\#\{i<t:b_i=s\}$, and let $S_s(j)$ be the position of the $(j+1)$st occurrence of $s$. Input row $i$ goes to $(b_i,R_{b_i}(i))$. At $i=S_s(j)$ exactly $j$ earlier bits equal $s$, hence $R_s(i)=j$ and the bit is $s$. Conversely, each input row is that unique occurrence. This gives inverse maps for $0\le j<R_s(n)$; the terminal count is not a record. Apply rank from root to leaf and select from leaf to root. Bijections compose. Stable ordering also takes a whole source range $[a,b)$ to the contiguous local range $[R_s(a),R_s(b))$, even when empty.

The [routing directory](../../../examples/fork_views/routing.rs) stores two cumulative counts per block of 512 source positions. `Partition::locate(j)` identifies the block and the residual occurrence index; repeated ends skip blocks empty on that branch. Scan at most eight words and clear at most 63 lower set bits to select the occurrence. Rank starts at a known block boundary and counts bits in at most eight words. At depth two, individual select costs two block searches; sequential merge could read route bits without any directory. This is a small fixed-alphabet **wavelet tree**, not a new data structure; see [Navarro, *Wavelet Trees for All*](https://users.dcc.uchile.cl/~gnavarro/ps/cpm12.pdf). Morph supplies the ordered partition search. The host defines membership, lifetime and payload.

## What counts forget

`a!` and `!a` yield the same four worker streams, including the same local annotations, branch counts, and nonempty-node shares. They disagree on the first source byte. No decoder of those streams and counts alone can always recover the root. In general, with leaf counts $n_j$ summing to $N$, there are $N!/\prod_j n_j!$ stable interleavings of *labeled* leaves. A fixed-length identifier for all of them needs at least the ceiling of the base-two log of that number in bits. The binary choices multiply down the tree: first interleave the two sides, then independently interleave each side's two children. The program prints the unrounded log via sums of log binomial factors. This is a worst-case bound given counts, not a compressed length promised for one source.

## When does one label replace the routing directory?

**Fold a strip of $2^k$ records exactly in half each time. One label
at any known depth recovers the entire order.** Number the face-up
panels from zero at the left, readable on either face. Each command
moves the whole left (0) or right (1) half **over** the other. Keep the
commands as a $k$-bit word $b$, earliest bit highest. Count depth from
zero at the top.

For $k>0$ let $F$ keep the low bit, reverse the other $k-1$ bits and
complement those reversed bits if the low bit is zero. This undoes
itself. Label $x$ and depth $z$ satisfy

$$z=F(x\oplus b),\qquad x=F(z)\oplus b.$$

So read $b$ as $x\oplus F(z)$, where $\oplus$ is XOR. At any one depth the
$2^k$ choices give distinct labels. Without other information all $k$
bits are necessary; a single panel needs none.

**Why.** Follow one panel. Let $P_j$ be the parity of its moves after
command $j$, starting at $P_0=0$. Turning over reverses the remaining
columns. Hence its side before step $j$ is label bit $x_j$ XOR
$P_{j-1}$, numbering from the high end. It moves exactly when that side
equals $b_j$, so $P_j=1\oplus x_j\oplus b_j$. At that step it enters
the upper half of the new stack if moved, the lower otherwise.
Later moves reverse that stack. Thus depth bit $j$ **from the low end**
is $1\oplus P_{j-1}\oplus P_k$, giving $F$ above.

**A flat packet is not a command history.** In the
[stamp folding test, Lemma 2.1](https://ajc.maths.uq.edu.au/pdf/58/ajc_v58_p275.pdf),
hinges alternate sides; on one side their depth intervals may nest or
be disjoint but cannot interleave. Four is the first ambiguous power
of two: with one or two panels the top fixes everything. Two left
folds give `2103`, yet `2310` has the same top and the same above/below
comparison at every hinge. The intervals for hinges `01` and `23` are
nested in the first packet and disjoint in the second. To make the
second, fold 0 under 1 and 3 over 2, then the right packet over the
left. Panel 2 turns over exactly once in both histories, yet the next
label is **1 or 3**. Only the first history uses the prescribed machine.

The [replay](../../../examples/fork_views.rs) turns physical columns and
stacks independently of the address rule through nine folds:
`cargo test --locked --offline --example fork_views folded_packet`.

## What the routing costs

```text run=1 from="64 source bytes"
64 source bytes, leaves [16, 8, 24, 16], completion order [3, 1, 0, 2]: all bytes and 18 repeat tags agree with source order
```

Both alternatives deliver the same $N$ payload bytes and $N$ single-byte tags. The `retained fields` row counts padded `u64` route words and both count directories, plus three `u64` lengths. The `per-item offsets` row includes four `u64` leaf lengths and either a `u64` per item or fixed-width indices packed together at $\lceil\log_2 N\rceil$ bits each ($0$ for $N\le1$). These are retained field sizes, not process memory or transmission timings. The executable intentionally builds the offset oracle as well as the index and copies the bytes into worker buffers. A borrowed rank/select **view** need not copy payload, but a remote worker cannot borrow another address space's slice. The collector checks every root rank, prefix and leaf offset against direct dispatch.

**When to use it:** repeated range queries and out-of-order leaf results make a shared index useful. For one sequential join the original two-bit leaf labels in source order suffice: $\lceil 2N/8\rceil$ bytes, less than the retained index fields. If the collector keeps the original input and can replay the routing function, even those labels are unnecessary. For a worker returning a handful of isolated records, carrying each selected offset directly can be cheaper than indexing the entire input. Dynamic reassignment needs a versioned or frozen route; changing today's share does not recover yesterday's path. No worker scheduler, fractional geometry or new kernel API follows from this experiment.
