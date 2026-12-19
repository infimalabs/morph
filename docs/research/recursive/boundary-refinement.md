# Where should the next three cells go?

A single grayscale value can represent a flat region cheaply. It can also hide an object. This [Rust experiment](../../../examples/refine.rs) gives four allocation policies exactly the same number of square cells to describe an image. It asks whether a branch can request more detail using only its perimeter. The answer changes with the image and the budget. A [later comparison](#letting-a-price-choose-the-cut) replaces the cell count with a price on bits and a hard cap, and lets each image choose its own depth.

```sh
# Two images a boundary sensor cannot distinguish; no external tools needed.
cargo run --offline --release --example refine
```

Keep the byte counts fixed and change only where the pixels go:

```sh
cargo run --locked --offline --release --example refine -- --patterns
```

Each [synthetic plane](../../../examples/support/patterns.rs) contains sixteen copies of every byte. The ramp at column $x$, row $y$ is $4x+\lfloor y/16\rfloor$. The diagonal starts each row $y$ columns later, wrapping at 64. The weave interleaves the left and right halves of each ramp row. Compare the same inputs as [pairs](coupling.md#what-rounding-hides-in-neighboring-bytes) or [byte streams](coder.md#compression-on-generated-records-and-rasters).

For your own input, `--raw LEAVES` reads exactly 4,096 row-major grayscale bytes from standard input. Append an unused PGM path to save the optimal reconstruction.

## The budget and the information available

Begin with one square. Every split replaces a square by four equal quadrants, so exactly $k$ splits leave $L=1+3k$ cells; their areas always sum to 4,096 pixels. Each cell emits the nearest byte to its mean (ties up). All policies use this same reconstruction. Only their choice of where to subdivide differs:

| Policy | Next split |
| --- | --- |
| Uniform | Largest area first. |
| Boundary | Maximize area times squared range of grayscale **on the perimeter**. This is a priority, not an upper bound on interior error. |
| Interior | Maximize actual squared error of the unsplit cell, reading the whole interior. This is not necessarily the greatest immediate error reduction. |
| Optimum | Plan the entire cut before making the first move; choose the least total squared error at exactly $k$ splits. |

Greedy ties go to the larger square, then the earlier Morton address. The boundary rule does not see interior values **to choose a split**. Computing its output means still needs interior sums, and this executable precomputes every statistic to compare the rules; it does not measure sensor acquisition cost or speed. The budget is cells, not compute time, and this comparison does not price bits; [the priced comparison](#letting-a-price-choose-the-cut) does.

## Why the reference is optimal

For a square with area $a$, sum $s$ and sum of squares $q$, the cost of painting it with byte $m$ is $q-2ms+am^2$. Completing the square shows the nearest integer to $s/a$ minimizes this cost. Call that minimum $e(v)$. If $D(v,b)$ is the optimal cost inside $v$ with exactly $b$ splits, then

$$D(v,0)=e(v),\qquad D(v,b)=\min_{b_0+\cdots+b_3=b-1}\sum_{i=0}^3 D(v_i,b_i)\quad(b>0).$$

Infeasible pixel splits are excluded. Every nontrivial cut first splits the root of its square; afterward the four costs add over disjoint pixels. Conversely every feasible four-way division of the remaining budget constructs a cut. Induction on height proves both bounds. The [reference](../../../examples/refine/optimal.rs) merges one child budget at a time and retains the winning split counts. For $M$ tree nodes and maximum $K$ splits, $O(M(K+1)^2)$ time and $O(M(K+1))$ storage are upper bounds; each stored row is also capped by the number of splits possible inside that square.

A second calculation does not use the cost formula. Quadrants are visited NW, NE, SW, SE. Interleaving the column and row bits makes each leaf one contiguous Morton interval. For **every** pixel, Morph's `Partition::locate` finds the leaf and local offset on that cut. The renderer checks the original address, writes the leaf byte, and sums squared differences against the source pixels. The program requires this number to equal the sum of node costs for all four policies and the reference value for its reconstructed witness.

## What happened

Total squared pixel error, smaller is better:

| Pattern | Leaves | Uniform | Boundary | Interior | Optimum |
| --- | ---: | ---: | ---: | ---: | ---: |
| Diagonal | 16 | 13,926,400 | 13,926,400 | 15,795,200 | 13,926,400 |
| Diagonal | 64 | 7,569,408 | 5,275,648 | 5,273,600 | 5,273,600 |
| Diagonal | 256 | 3,768,320 | 547,840 | 547,840 | 547,840 |
| Ramp | 16 | 1,392,640 | 1,392,640 | 1,392,640 | 1,392,640 |
| Ramp | 64 | 344,064 | 344,064 | 344,064 | 344,064 |
| Ramp | 256 | 81,920 | 81,920 | 81,920 | 81,920 |
| Weave | 16 | 17,121,280 | 17,121,280 | 17,121,280 | 17,121,280 |
| Weave | 64 | 16,859,136 | 16,859,136 | 16,859,136 | 16,859,136 |
| Weave | 256 | 16,793,600 | 16,793,600 | 16,793,600 | 16,067,840 |

**A decisive failure at seven leaves.** Place a white 12×12 patch strictly inside the northwest 16×16 block of an otherwise black northwest quadrant. In a second image translate the patch by `(32,32)`, into the southeast quadrant. Both images have identical all-black boundaries at the root and at **all four** children. After the mandatory root split only one further split fits. The first image wants the northwest quadrant; the second wants the southeast. Spending that split on the occupied quadrant produces error 4,096,624; spending it anywhere else produces 8,046,864. No deterministic policy given only those same boundaries and addresses can make both optimal decisions. Randomization can change which case loses, not guarantee both wins.

**Decision.** On the diagonal, perimeter contrast matches the optimum at 256 leaves. At 16 leaves even the uniform grid beats the greedy rule that reads the whole interior. On the weave, adjacent columns differ by 128 within each pair. A square cannot separate them until it reaches individual pixels. At 256 leaves only the planner spends enough splits in one place to beat the grid. Morph supplies the address after the cut; the sensor, distortion measure and right to refine belong to the consumer. Quadtree image approximation is established work: see [Shusterman and Feder, *Image compression via improved quadtree decomposition algorithms* (1994)](https://pubmed.ncbi.nlm.nih.gov/18291920/).

## Letting a price choose the cut

A fixed leaf count makes the caller guess how much detail an image holds. Here the caller sets a price on bits, in squared-error units, and a hard cap on leaves. The [priced comparison](../../../examples/refine/priced.rs) sends a cut in preorder: one shape flag for each visited square larger than a pixel, then eight bits per leaf value. A fixed grid's decoder knows the depth, so a grid sends values only. The bill is distortion plus price times bits.

The priced cut minimizes that bill over every cut within the cap. Its law is one comparison per square, bottom-up. With price $\lambda$, $e(s)$ the squared error of a square's mean, and $f_s=1$ for a square larger than a pixel or $0$ for a pixel,

$$B(s)=\min\Bigl(e(s)+\lambda(f_s+8),\ \lambda f_s+\sum_{i=0}^3 B(s_i)\Bigr),$$

and a tie keeps the leaf. A split whose children stay whole therefore pays only when it removes more than $28\lambda$ of error, or $24\lambda$ when the children are pixels and send no flags. If the root's choice has more leaves than the cap allows, the [exact-budget frontier](#why-the-reference-is-optimal) runs on the same priced costs and the cheapest split count within the cap is kept. No named algebraic root or reciprocal enters this law, the grids or the oracle: the price and cap adapt depth, and equal quadrants are a format fact. Where the split share is free and the two answers cost $a$ and $b$, [the best share is the root of $x^a+x^b=1$](cost-cut.md): the golden, plastic and supergolden shares for costs 1:2, 2:3 and 1:3.

Every arm here is an offline encoder that has read all 4,096 pixels into the same 5,461 square summaries; none is a perimeter-only sensor. Each cut is written to bits and decoded from the bits and the raster width alone. The decoder must read every bit, paint every pixel exactly once and reproduce the billed distortion; `Partition::locate` checks the Morton addresses as before. A test compares the priced cut on 8×8 rasters with all 83,522 cuts at five prices and eight caps, including caps that bind.

`cargo run --offline --release --example refine` prints the comparison at a price of 1,024 and a cap of 256 leaves after the seven-leaf lines; `--priced PRICE CAP` runs it on a raw raster from standard input. Each fixture prints every grid within the cap, the least-error cut that spends the whole cap, and the priced cut.

The CLI rejects any price for which it cannot guarantee a representable bill before reading the raster. The bound covers the unconstrained tree considered before applying the leaf cap, even when only the root is requested.

**Stopping.** On a flat square or faint noise, refinement does not pay:

```text run=1 from="flat gray, price 1024" rows=0-1,6-7,9-10,15-16
flat gray, price 1024 per bit, at most 256 leaves: perimeter range at the root and its quadrants [0, 0, 0, 0, 0]
  grid depth 0: 1 leaf, the whole raster; 8 bits, distortion 0, bill 8192
  least error at the cap: 256 leaves at depths 1-6, by quadrant [1, 1, 1, 253]; 2141 bits, distortion 0, bill 2192384
  priced: 1 leaf, the whole raster; 9 bits, distortion 0, bill 9216
faint noise, price 1024 per bit, at most 256 leaves: perimeter range at the root and its quadrants [4, 4, 4, 4, 4]
  grid depth 0: 1 leaf, the whole raster; 8 bits, distortion 8079, bill 16271
  least error at the cap: 256 leaves at depths 1-6, by quadrant [58, 1, 91, 106]; 2281 bits, distortion 7270, bill 2343014
  priced: 1 leaf, the whole raster; 9 bits, distortion 8079, bill 17295
```

The priced cut keeps the whole raster for 9 bits; spending the cap costs 2,192,384 and 2,343,014. A depth-0 grid is cheaper by the one shape flag it does not send, 8,192 against 9,216. A grid wins only when its caller has already chosen the right depth.

**Refinement.** At the same price and cap the hidden patch earns its detail:

```text run=1 from="hidden northwest, price 1024" rows=0,3,6-8,9,15-16
hidden northwest, price 1024 per bit, at most 256 leaves: perimeter range at the root and its quadrants [0, 0, 0, 0, 0]
  grid depth 2: 16 leaves at depth 2, by quadrant [4, 4, 4, 4]; 128 bits, distortion 4096624, bill 4227696
  least error at the cap: 256 leaves at depths 1-6, by quadrant [127, 1, 1, 127]; 2173 bits, distortion 0, bill 2225152
  priced: 130 leaves at depths 1-6, by quadrant [127, 1, 1, 1]; 1117 bits, distortion 0, bill 1143808
  work after reading 4096 pixels into 5461 square summaries: priced 5461 visits and 0 merges (the cap does not bind); least error at the cap 123282 merges
hidden southeast, price 1024 per bit, at most 256 leaves: perimeter range at the root and its quadrants [0, 0, 0, 0, 0]
  least error at the cap: 256 leaves at depths 1-6, by quadrant [1, 1, 1, 253]; 2169 bits, distortion 0, bill 2221056
  priced: 130 leaves at depths 1-6, by quadrant [1, 1, 1, 127]; 1117 bits, distortion 0, bill 1143808
```

The priced cut puts 127 of its 130 leaves in the occupied quadrant, refines down to single pixels there, and decodes exactly. It stops below the cap at about half the bill of spending all 256 leaves and about a quarter of the best grid's, depth 2. The perimeter ranges are zero at the root and every quadrant, exactly as for the flat square. A perimeter tie is not evidence of a flat interior; only the interior sums separate these images.

**A binding cap.** Loud noise earns 241 leaves, just under the cap. At a cap of 64 the price has nothing left to choose:

```text run=1 from="loud noise, price 1024 per bit, at most 256" rows=0,6-8
loud noise, price 1024 per bit, at most 256 leaves: perimeter range at the root and its quadrants [252, 254, 254, 247, 253]
  least error at the cap: 256 leaves at depths 2-6, by quadrant [43, 70, 88, 55]; 2313 bits, distortion 20033651, bill 22402163
  priced: 241 leaves at depths 2-6, by quadrant [43, 70, 88, 40]; 2169 bits, distortion 20173556, bill 22394612
  work after reading 4096 pixels into 5461 square summaries: priced 5461 visits and 0 merges (the cap does not bind); least error at the cap 123282 merges
```

```text run=1 from="loud noise, price 1024 per bit, at most 64" rows=0,5-7
loud noise, price 1024 per bit, at most 64 leaves: perimeter range at the root and its quadrants [252, 254, 254, 247, 253]
  least error at the cap: 64 leaves at depths 1-6, by quadrant [1, 1, 43, 19]; 589 bits, distortion 21907642, bill 22510778
  priced: 64 leaves at depths 1-6, by quadrant [1, 1, 43, 19]; 589 bits, distortion 21907642, bill 22510778
  work after reading 4096 pixels into 5461 square summaries: priced 5461 visits and 37266 merges (the cap binds); least error at the cap 37266 merges
```

With the cap binding here, the priced cut is the least-error cut at the cap, found by the same merges. When the cap does not bind, the choice costs one pass over the summaries.

**Decision.** A price and a cap can replace the leaf count. Without any caller-chosen count, the priced cut kept the flat square and faint noise whole and refined only where detail paid. A grid whose depth was already right beat it by one flag. These are synthetic fixtures; no result on a real image is claimed.

## When each probe has to earn its read

Run `cargo run --locked --offline --release --example refine -- --locate`. A caller knows one marked pixel exists but not where. The two locators can ask exactly the same question: does this interval in Morton order contain detail? Morton order retains the quadrant order without restricting an interval to a square. The dear “yes” keeps the probed suffix; the cheap “no” certifies it empty and keeps the prefix. The two locators split at the rounded price-derived share or at half. The existing priced equal-quadrant encoder and a full raster read instead acquire each pixel once. Codec bits are reported separately from observation cost; these two format baselines are not region-query algorithms.

The [capacity law](cost-cut.md#the-optimum-without-searching) is \((E^b-E^{b-a}-I)C=0\), where \(E\) shifts the budget one credit forward and \(a,b\) are the two answer charges. Its positive growth root \(g\) determines the cheap share \(g^{-a}\); equivalently solve \(x^a+x^b=1\) for \(x=1/g\). Equal prices halve. At `1:2`, `2:3`, and `1:3`, the operator polynomials are \(g^2-g-1\) (golden), \(g^3-g-1\) (plastic), and \(g^3-g^2-1\) (supergolden). The odds are \(g^{b-a}\); in particular the last odds are the square of the growth root. The experiment solves for the share, not by selecting any named scale. The output checks the rounded rule starting at every position of every size from 2 to 64 against an independent minimax table.

With \(n\) candidate sites, spread the pixel intensity \(A\) evenly over them. Every possible true position then has squared error \(D(n)=A^2(1-1/n)\). For a price \(\lambda\) per acquisition credit, take the split only if **both** answers guarantee \(D(n)-D(k)>\lambda c\) for the answer's surviving size \(k\) and largest acquisition cost \(c\). Keep the current region on a tie. This is a one-probe price rule, not the minimax solution of a joint cost-and-distortion problem. The exact minimax comparison uses price zero and native region answers. A scan-backed probe pays for each pixel it actually inspects *plus* its outcome tariff, all in observation credits. A negative scan inspects the entire region, not its rim; a positive scan may stop upon finding a mark. The maximum possible scan length is used before a probe, and actual reads are charged after. Price-derived shares are not optimality claims once area-dependent scanning enters the bill.

The scan-backed locator loses to a full read even at zero distortion: when the mark is first, exact search inspects the other 63 pixels via disjoint suffixes and pays more than one negative-answer charge, versus 64 credits to read everything. An ideal native answer can instead rule out that entire interior without paying a separate pixel-read charge. Do not transfer the ideal result to an instrument that implements the answer by scanning.

With several marks and a known nonempty root, a positive parent can have two live children. They compete along with other unresolved regions: a probe against a queried area of \(m\) pixels gets the conservative exposure bound \(m A^2\) divided by its maximum observation cost. Select the highest ratio above the common price that fits the remaining grant. Unknown siblings must earn their own probe; a negative answer against a positive parent can certify its other child is nonempty. Unresolved pixels are left black. The scorer reports the worst remaining region by missed marks, not only the total found. The exposure bound is not an expected improvement and the multi-mark policy has no optimality claim.

## Answer a crop from exact tile sums

Ship the 64 Morton-ordered 8×8 tile sums before the crop is known.
For a declared menu, group each tile's pixels by which rectangles contain
them. An atom of \(n_i\) pixels realizes every integer sum from \(0\) to
\(255n_i\) by filling pixels in order. Retain only atom assignments with
total \(S\), then identify assignments giving the same vector of rectangle sums.
For one cut through \(k\) of \(n\) pixels this gives the exact interval
\([\max(0,S-255(n-k)),\min(S,255k)]\). Tiles vary independently.

If the menu exposes the disjoint atoms covering the tile, the number \(C\)
of answer vectors is \([z^S]\prod_i(1+\cdots+z^{255n_i})\). A shared enumeration
of the attainable vectors takes \(\lceil\log_2 C\rceil\) fixed payload bits
given the total. For overlapping rectangles count the **distinct answers**:
the two diagonals of a 2×2 tile agree on its total and its top and left strip
sums, but adding a corner separates them. With levels 0–3 and total 3,
the strips have 16 possible answers; adding the corner gives 20, raising
the payload from four bits to five. This is not a wire bill, a new tile
right, or a renewed lease.

Both hosts stop when the aggregate interval decides the threshold. Otherwise
they can request the eligible tile with the widest interval, breaking ties in
Morton order. This priority does not optimize the bill.

```sh
refine() { cargo run --quiet --locked --offline --example refine -- --crop "$@"; }
refine encode 17 < image.gray > summary.bin
refine ask 17 7 7 2 2 200 2 all summary.bin
# If the receiver requests Morton tile 0:
refine tile 17 0 < image.gray > tile.bin
refine ask 17 7 7 2 2 200 2 all summary.bin 1 tile.bin
```

The image is exactly 4,096 row-major gray bytes. The ask arguments after
the snapshot stamp are `X Y WIDTH HEIGHT THRESHOLD DEADLINE RIGHTS SUMMARY`,
followed by `ARRIVAL FILE` pairs in request order. `RIGHTS` is `all`, `-`
for no pixels, or a hexadecimal bitmask of authorized Morton tiles. The
receiver knows only transported values, not the original image. A tile
packet must answer the current request, carry the same stamp, arrive on
time, and agree with the corresponding exact sum. A copy of a different
image under the same stamp is not authenticated; retention and stamps are
host responsibilities. The byte format is a fixture, not an image format.

`refine --crop demo` compares one shared summary for coherent tile rounds,
a crop crossing four tiles, and a dense crop with direct row-major crop
and full-plane transfers. Both raw controls have the same source access
and deadline. It counts payload and framing, not disk or transport
latency. A one-off small crop can cost less as raw bytes, and packets
that miss the deadline do not improve the result.
Run `cargo test --locked --offline --example refine crop` for exhaustive
tiny menu counts, the equal-summary patch, and rejected refinement controls.

### When can a paid tile answer another crop?

`refine --crop series` sends the common summary before any crop is released.
The receiver may reuse a validated tile of the same capture for eight turns
from its arrival, excluding the expiry turn. Reuse never extends that clock
and still requires the later query's tile permission. A reply arriving after
one cutoff still costs bytes; it may answer a later permitted crop before
expiry. A stale reply, denied release, or tile the source never retained
cannot. The retaining and forgetful arms have the same expiry; the latter
also drops access across query IDs.

The replay compares those arms to prepublishing the explicitly authorized
tile bank and to requesting each raw row-major crop. All use the same
half-duplex link: 64 stuffed bytes per turn, each frame starting on a fresh
turn. The bill includes addresses, stamps, escapes and frame terminators,
and counts late traffic through drain. The tiny four-tile witness has a
two-read hindsight certificate that the widest-first rule finds in three;
the first wide reading is truthful but cannot decide the threshold. For a
single one-pixel crop the direct request and reply are cheaper than the
summary alone.

```sh
cargo run --locked --offline --example refine -- --crop series
cargo run --locked --offline --example refine -- --crop series queries.txt < image.gray
```

Each `queries.txt` row is `ID RELEASE X Y WIDTH HEIGHT LIMIT DEADLINE RIGHTS`.
Windows must be ordered and disjoint except for shared endpoints. In caller
mode the producer retains and preauthorizes the whole capture; the per-row
mask still limits what evidence can be used for that crop. The built-in tape
has a smaller prepublication grant.

### Can a tile survive a new capture?

**Equal sums do not authorize reuse.** Swap the pixel at `(8,7)` with
the one at `(8,0)`. The tile sum stays fixed, but a point crop can cross
its limit. The [two-capture replay](../../../examples/refine/crop_series/change.rs)
lets the trusted camera compare all 4,096 pixel pairs. It publishes one
equality bit per tile, with its source and both capture stamps. These are
trusted statements, not authentication. Producing the map requires the
old plane at the camera; the client carries only admitted, unexpired tile
payloads and their original leases.

```sh
cargo run --locked --offline --example refine -- --crop series --change
cargo run --locked --offline --example refine -- --crop series --change old.gray new.gray 10 queries.txt
```

Use two 64 by 64 row-major grayscale byte files and the query format
above. The number is the change turn. Include queries on both sides:
an old window must close by that turn, and a release on it uses the new
capture. Both planes allow fresh reads subject to the query mask. The
certifying arm waits for the new summary and the separately authorized
map; neither extends pixel expiry or overrides a denial. An old reply
still in flight at the change consumes link time but cannot cross over.

On the wide crop the unchanged boundary tile is usable at turn 14;
dropping it and buying it again takes until 16. The sparse point query
instead needs a changed tile. Direct pixels win and the extra map pushes
the new tile past the cutoff. Compare the printed wire totals, occupied
turns, final arrival and client pixel bytes separately from the camera's
comparison work. No exchange rate between them is assumed.
