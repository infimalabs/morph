# The price of sending the tree

[Integer recoupling](integer-recoupling.md) lets a receiver regroup a summary without reading the underlying samples. On a moving edge, the cheapest per-frame tree beats every fixed tree even after paying for its shape, but an adjacent predictor beats both.

## Send a frame to another process

```sh
cargo run --offline --release --example summary_basis -- encode 170 102 170 1386 2310 1386 2310 1386
cargo run --offline --release --example summary_basis -- decode 5748080019cefc
```

```text run=1 from="5748"
5748080019cefc
```

```text run=2 from="["
[170, 102, 170, 1386, 2310, 1386, 2310, 1386]
```

The encoder and decoder run in different processes. The decoder gets the hex packet, not the samples. The agreed format fixes eight cell masses over a 64-byte frame; their ends appear in the comparison below. Changing those masses changes the format. Truncation can invalidate a frame, but there is no checksum: a different valid frame can decode successfully.

## What is optimal?

The 9-bit header identifies one of the $C_7=429$ ordered binary trees with eight leaves; ranks 429–511 are invalid. In preorder, enumerate shapes by left subtree size, then left and right Catalan ranks. The 14-bit root sum is at most $64\cdot255=16320$. For each internal node, predict its left sum by flooring the parent sum times the child’s mass fraction. Write the signed residual $e$ as $z=2e$ for $e\ge0$, $z=-2e-1$ otherwise. Its order-zero Exp-Golomb word consists of $k=\lfloor\log_2(z+1)\rfloor$ zero bits followed by the $k+1$ binary digits of $z+1$. Append zero bits to the next byte at the end of each frame. The [wire decoder](../../../examples/summary_basis/packet.rs) reads each left sum from this prediction and residual; subtraction gives the right sum. Preorder makes both sums available before decoding descendants. The leaf widths bound the output ranges. A frame of 32 bytes is ample: even using the total as the bound on every residual gives at most $9+14+7(29)=226$ bits.

Let $c(i,k,j)=2\lfloor\log_2(z+1)\rfloor+1$ for the split of frozen cells $[i,j)$ at $k$. The [selector](../../../examples/summary_basis.rs) uses

$$F(i,i+1)=0,\qquad F(i,j)=\min_{i<k<j}\{F(i,k)+c(i,k,j)+F(k,j)\}.$$

**Proof.** Every candidate tree has exactly one root split. Its two child sums depend on the underlying cells, not the internal shapes. Replacing either subtree by a cheaper one changes neither the other subtree’s costs nor the root’s cost. Induction on span gives the optimum; ties select the lowest Catalan rank. The root width and tree ID cost are constant across candidates, and byte alignment is monotone in the bit count. This is optimal *for the stated packet*, not over all lossless encodings. Time $O(n^3)$, working space $O(n^2)$ excluding the optional exhaustive verifier. Choosing a minimum additive cost over a family of bases is classical; compare [Coifman and Wickerhauser](https://ieeexplore.ieee.org/document/119732). Their wavelet-packet basis family is not this set of all ordered trees.

## Matched costs in bytes

Run `cargo run --offline --release --example summary_basis` to compare the encodings below.

For each frame the replay checks the selector’s cost and winning rank against all 429 shapes, then writes the paid packet and checks all eight decoded sums. The other columns count bytes, rounding up per frame. `Raw` gives each sum its own fixed-width field. `Delta` sends the first sum directly, then predicts each sum from the preceding cell’s mean and the new mass, flooring once and using the same residual code as the tree. `Best fixed` gives the decoder the cheapest single tree for the whole workload for free. `Adaptive free` omits each frame’s shape and cannot stand alone.

```text run=3 from="64 samples," rows=0-3
64 samples, fixed ends [10, 16, 26, 32, 42, 48, 58, 64]; 429 shapes, 9-bit adaptive header, byte-aligned frames
constant: 256 frames; raw 3072 B, delta 768 B, best fixed 768 B, adaptive free 768 B, adaptive paid 1024 B
moving edge: 252 frames; raw 3024 B, delta 1512 B, best fixed 2448 B, adaptive free 1512 B, adaptive paid 1764 B
unrelated cell levels: 256 frames; raw 3072 B, delta 4852 B, best fixed 4622 B, adaptive free 4116 B, adaptive paid 4372 B
```

The edge has levels 17 and 231; only its location changes. A tree can put the edge at its root, leaving zero residuals below. `Delta` pays for one jump without sending a tree.

**Pack the sums in pairs.** Each 10-byte cell followed by a 6-byte cell gives sums $0\le x\le2550$ and $0\le y\le1530$. `Raw` spends $12+11$ bits per pair, or 92 bits padded to 12 bytes per frame. Instead, $1531x+y$ fits in 22 bits; division by 1531 recovers $x$ as quotient and $y$ as remainder. Four pairs take **11 bytes**. This is the minimum fixed width for arbitrary byte inputs: every sum in each range is attainable independently and $2^{87}<(2551\cdot1531)^4<2^{88}$.

The program also evaluates complete frames of [generated field records](../../../examples/support/snapshot/field-records.txt). The tree, paired sums and `Raw` all recover cell sums, not original bytes.

**Choose by the operation.** A simpler control beats the paid tree on the moving edge and on unrelated cell levels. If the receiver also needs to navigate groups, count index bytes and measure query work.

## Can a cheap return to an earlier cut pay for retuning?

Reusing a previous cut saves its description only if both ends know which one is retained. Compare fixed and retuned predictions on the same input, counting residuals, the reuse tag and any replacement cut. The adaptive-free and adaptive-paid columns above illustrate the distinction: omitting the choice changes the bill, but no longer describes a standalone frame.

## Can a new measurement locate a child fault?

A bad parent summary may arise from either child. To locate the fault, acquire a reading that differs between those possibilities. Recomputing a parent from the same corrupted bus is not an independent check.
