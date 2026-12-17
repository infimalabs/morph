# One ticket, two addresses

A line needs a time slot and a worker shard. Can both be read from one of Morph's existing positions? Yes for spreading slots and balancing **ticket counts**. No for guaranteeing equal **bytes** or equally occupied **pairs** on short runs.

```sh
cargo run --locked --offline --release --example ticket
cargo run --locked --offline --release --example ticket -- table 4093 512
```

The [example](../../../examples/ticket.rs) prints exact counts. `table START COUNT` includes the complete shard-by-slot matrix for each rule; IDs wrap at `u64::MAX`. The placement itself uses no table. The tables in the example measure it.

## What is exact

Let $D=2^{64}$, let $A$ be the odd multiplier of [`turn::golden`](../../../src/turn.rs), and write $p_t=At\bmod D$. The slot in a range of $K$ is [`rank`](../../../src/turn.rs), $\lfloor Kp_t/D\rfloor$. The shard among $m$ workers is $p_t\bmod m$.

**Every block, not just an aligned block.** If $m=2^b$ divides $D$, then $p_t\bmod m=At\bmod m$. The $m$ consecutive tickets starting anywhere contain every residue once; multiplying by an odd number permutes those residues. This also holds across counter wrap. For $N=qm+r$ consecutive tickets each shard receives $q$ or $q+1$, with exactly $r$ getting the extra ticket. In particular, the low end differs from ordinary ticket round-robin only by a fixed permutation of worker labels. It does not improve round-robin's fairness.

**Why not other counts?** Suppose *every cyclic* window of length $m$ contained each shard once. Shifting that window by one removes and adds the same shard, so the shard sequence has period $m$ as well as $D$. Its period then divides $\gcd(m,D)$. To visit $m$ distinct labels requires a period at least $m$, hence $m\mid D$. Over the *entire* counter cycle the permutation $p_t$ still gives $\lfloor D/m\rfloor$ or $\lceil D/m\rceil$ per shard, which is not a short-window promise. The scan compares each shard count on the same starting tickets. Its two fields are worst spread and first start attaining it; the tests also slide across counter wrap.

```text run=1 from="m-ticket windows"
m-ticket windows at all starts 0..4096 (end excluded): worst shard spread @ first start
  1 shards: 0 @ 0
  2 shards: 0 @ 0
  3 shards: 3 @ 3
  4 shards: 0 @ 0
  5 shards: 2 @ 0
  6 shards: 2 @ 0
  7 shards: 2 @ 0
  8 shards: 0 @ 0
  10 shards: 2 @ 0
  12 shards: 2 @ 0
  15 shards: 2 @ 0
  16 shards: 0 @ 0
  32 shards: 0 @ 0
  64 shards: 0 @ 0
  128 shards: 0 @ 0
  256 shards: 0 @ 0
```

**Joint coverage is not the product of two short-window guarantees.** For $K=64,m=8$, the high six and low three bits of $p_t$ are disjoint: fixing a pair leaves 55 free bits. Every pair therefore occurs exactly $2^{55}$ times over a full cycle. For a fixed shard, however, successive tickets are eight apart; their positions advance by $8A\bmod D$, not by independent draws. Reading *both* addresses from the high end makes things worse: the shard then equals $\lfloor\text{slot}/8\rfloor$, so 448 of the 512 pairs never occur.

## Which address can run as a smaller clock?

An address can preserve order without preserving time. Compare two reads of the **same width** $k$ from a $w$-bit position, with $0<k<w$. One tick adds an odd $A$ modulo $2^w$. The low read $L_k(p)=p\bmod 2^k$ obeys $L_k(p+A)=(L_k(p)+A)\bmod 2^k$, including at wrap. Reducing first to $k$ bits and then to $j<k$ is the same as reducing straight to $j$. This is a **clock morphism**: reading then ticking gives the same result as ticking then reading. It does not preserve numeric order: $2^k-1$ maps to the last label and $2^k$ to zero.

The high read is the ordered dyadic cell $H_k(p)=\lfloor p/B\rfloor$, where $B=2^{w-k}$. Write $p=hB+r$ and $A=aB+s$. The next label is $h+a+[r+s\ge B]$ modulo $2^k$. Knowing $h$ alone loses that carry. For Morph's actual golden increment $A$, the adjacent positions $2^{64}-1-A$ and $2^{64}-A$ both read **slot 24** among 64. One tick later they read **63 and 0**.

How much must a slot clock remember to predict *every* later slot, without another ticket or phase read? All $B$ residual values are distinguishable. Take $r<r'$ in one cell. Since $A$ is odd, some tick puts the smaller residual at $B-1$ modulo $B$; the larger then lies in the next cell, even at the wrap seam. Retaining $r$ is sufficient, and fewer than $B$ states per cell cannot suffice. This is a statement about future reads, not the cost of one immediate carry.

`cargo test --locked --offline --example ticket` checks the native wrap pair and all odd increments, proper read widths and within-cell pairs on two- through six-bit words. The nested **high** reads illustrate refinement like the branches of a finite sign tree. That resemblance alone makes them neither clock morphisms nor surreal arithmetic.

## What the finite blocks say

Compare short prefixes at start zero. The empty arc counts consecutive empty **slots** around the circular time window, not empty shard-slot pairs.

```text run=1 from="start 0, 16 tickets"
start 0, 16 tickets; ideal count per pair = 16/512
rule              shard min..max  slot min..max  joint min..max  empty pairs  longest empty slot arc
golden high/low   2..2  0..1  0..1  496  5
golden high/id    2..2  0..1  0..1  496  5
id mod/mod        2..2  0..1  0..1  496  48
mixed high/low    1..3  0..2  0..1  496  12
golden high/high  1..3  0..1  0..1  496  5
striped grid      2..2  0..1  0..1  496  6
```

```text run=1 from="start 0, 512 tickets"
start 0, 512 tickets; ideal count per pair = 512/512
rule              shard min..max  slot min..max  joint min..max  empty pairs  longest empty slot arc
golden high/low   64..64  6..9  0..4  295  0
golden high/id    64..64  6..9  0..4  295  0
id mod/mod        64..64  8..8  0..8  448  0
mixed high/low    57..72  4..17  0..7  197  0
golden high/high  63..65  6..9  0..9  448  0
striped grid      64..64  8..8  1..1  0  0
```

Changing the start changes the holes left by golden high/low. A longer prefix covers every pair but does not give equal counts:

```text run=1 from="start 4093, 512 tickets"
start 4093, 512 tickets; ideal count per pair = 512/512
rule              shard min..max  slot min..max  joint min..max  empty pairs  longest empty slot arc
golden high/low   64..64  6..9  0..4  297  0
```

```text run=1 from="start 0, 4096 tickets"
start 0, 4096 tickets; ideal count per pair = 4096/512
rule              shard min..max  slot min..max  joint min..max  empty pairs  longest empty slot arc
golden high/low   512..512  63..66  5..11  0  0
```

These are contiguous tickets, not guarantees for arbitrary populations. [Retry slots](../../../examples/retry_slots.rs) asks about minimum spacing instead.

**A simpler choice when both dimensions are fixed.** Write $t=8q+r$ with $0\le r<8$. Use shard $r$ and slot $(q+8r)\bmod64$. For a given shard a target slot determines $q\bmod64$, hence exactly one ticket modulo 512. Every 512 consecutive tickets cover the grid once, even across `u64` wrap. The trade-off: this layout uses the grid dimensions, and successive visits to one worker hit adjacent slots. Choose it for exact joint occupancy on that grid, not for spreading one worker's visits across the window.

## Tickets are not bytes, and a schedule is not a secret

Assign one global ticket per line of the generated field records. Each LF belongs to the preceding line; an unterminated final line keeps its actual bytes. Compare peak lines per slot with the byte loads in shard order. Remainder placement and golden high/low have the same shard loads up to relabeling.

The periodic control puts the large value on every eighth ticket. The low-end shard gets equal ticket counts but not equal bytes; the striped grid also loses here. The public mixer spreads the load differently but gives no equal-count guarantee.

```text run=1 from="512 tickets: 64 bytes" rows=0,1,4,6
512 tickets: 64 bytes every eighth ticket, one byte otherwise
golden high/low   bytes [4096, 64, 64, 64, 64, 64, 64, 64]; last shard + 5: 511/511 predictions
mixed high/low    bytes [690, 569, 435, 503, 387, 380, 756, 824]; last shard + 5: 57/511 predictions
striped grid      bytes [4096, 64, 64, 64, 64, 64, 64, 64]; last shard + 5: 0/511 predictions
```

For eight shards the low-end step is $A\bmod 8=5$. Adding five to the previous shard modulo eight predicts the next low-end shard without a ticket number. Compare the predictor on the mixed-word row. That mixer is not secret either: anyone with a ticket and its rule can compute the address. Use neither for an assignment that must stay unpredictable. No kernel change.
