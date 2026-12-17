# Does a good first palette predict the next colors?

**No.** On six fixed clusters Morph beats progressive median cut at
two colors, loses at 16 (577.38 vs 100.29 mean squared error) and wins
again at 64 (5.72 vs 14.08). On held-out clusters its worst relative
loss by family mean comes at 16. Keep the ordinary alternatives.

## What the first comparison measures

Each stream keeps its first centroid and appends RGB bytes without
replacing earlier colors. Reassign each pixel to the nearest received
color, keeping the earlier index on ties. Adding a choice cannot increase
mean squared error across encoded RGB channels. So the worst error over
prefixes 2–64 **is the two-color error**. It says nothing about which
stream wins later, or perceived quality.

Morph alternates plastic and golden odds for [whole cuts](../proofs/weights.md#whole-unit-boundaries-ends)
on the widest channel and uses the alternating size ladder for refinement
order. Compare progressive median cut, dyadic midpoint splits, coarse-to-fine
octree cells and ordered k-means++ seeded by image name. The median
arm borrows [Heckbert’s longest-axis count split](https://www.cs.cmu.edu/~ph/ciq.ps.gz),
not his freedom to average the final boxes into a fresh palette.

The fixed gate requires strictly lower worst error than **every** rival
on **every** non-noise family with no extra bytes. Morph wins only on
clusters; octree wins the gradient and dyadic the hard edges. Generated
noise earns no credit. In a separate [recording replay](../README.md#replay-recordings),
each input renders 10,080 minute counts in 4,096 adjacent bins, encoding
each load and its two neighbors relative to that trace’s peak. Morph wins
on Google but loses the worse case, Helios, 3,123.70 vs 1,528.98 dyadic.

At two colors each 4,096-pixel image takes six palette bytes, a 512-byte
map and 8,192 distance checks. Equal snapshots need not cost the same
to update. Only changed positions need the new index: at 15→16 on
clusters, 308 Morph changes vs none for median cost 462 vs zero bytes
at 12 bits per position, before framing and the new RGB triple. No
patch codec was timed. `build_reads` counts source components through
emission, not sorting, boundary searches or cached scans.

## How can the only bright pixel disappear?

Morph, median and dyadic retain both children for splitting but send
only the centroid with larger count times squared distance from the
parent, **even if that parent was never sent**. For distinct exact means
$x,y$ with counts $m,n$ and parent $p=(mx+ny)/(m+n)$, the ratio
$m\lVert x-p\rVert^2/(n\lVert y-p\rVert^2)=n/m$ favors the smaller child. Byte rounding
can break ties.

Three black pixels and one `(250,251,252)` give Morph a root `(63,63,63)`.
Of two pairs, black lies farther from the root than `(125,126,126)`.
Splitting that unsent mixed pair nominates black again: farther from
its rounded mean than the bright pixel. The duplicate is dropped without
trying the runner-up. Padding with black leaves the bright pixel gray.
This explains a later failure, not the first split where the root was sent.

## Held-out images at equal bytes

Generate 128 distinct 32×32 images per family. At $k=2,4,8,16,32,64$
colors charge $3k+1024\log_2(k)/8$ bytes for the palette and packed map,
not cumulative traffic. Compare Morph’s mean with the lowest append-only
mean at each budget. For tails, compare on each image with its own best
append-only error at each budget, then take that image’s largest excess.

| Generated family | Largest mean excess | Per-image P90 / maximum | Median cut within 10% at all six budgets |
|---|---:|---:|---:|
| Six jittered clusters | 1,780.83% at 16 vs dyadic | 5,448.58% / 9,979.34% | 0/128 |
| Crossing ramps | 130.93% at 4 vs octree | 457.30% / 1,053.59% | 1/128 |

Both exceed the 20% research cutoff. Even the median-cut reference
rarely clears its target. Rebuilding equal-count bins from scratch
helps at two colors but loses to Morph at 64 on both family means.
It pays the same snapshot bytes, not for replacing prior entries or
refitting, so cannot set the streaming denominator.

[Replay](../../examples/progressive_palette.rs):

```sh
cargo run --locked --offline --release --example progressive_palette
cargo run --locked --offline --release --example progressive_palette -- --held-out
cargo test --locked --offline --example progressive_palette an_unsent_parent
```

To add the measured cohort, prepare `trace` and `helios` under `target/replay` with `corpus` and pass both files:

```sh
cargo run --locked --offline --release --example progressive_palette -- --recorded target/replay/trace/submits.tsv target/replay/helios/helios-earth.tsv
```
