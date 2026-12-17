# What does fill ask of a float?

**One sign is not one cell.** Deciding whether a bisector misses the closed unit disk needs at most 933 64-bit limbs in the flat reader’s exact calculation. Some finite binary64 sites need all 933. This says nothing about the space for the neighbours of a dot or the hull of a layout. Nor does an exact sign make the returned radius an upper bound.

## What is exact?

The [readers' contract](../../../src/experimental/fill.rs) separates which candidates belong to a cell from how far away they are. The [flat disk](../../../src/experimental/fill/disk.rs) decides membership for the binary sites supplied. The [bent disk](../../../src/experimental/fill/curved.rs) and its rim use the sites **after** the admission rule has divided a slight overshoot by its computed length. If rounding the bent addresses could change a hull sign, the finder goes back to those sites. The sphere's finder decides signs for projected, rounded addresses, not the original directions. The solid ball uses spatial boxes instead. All these readers round distances.

**An exact test on a rounded corner can still give the wrong answer.**
Take sites $(9/16,\pm1/4)$ and $(1/2,1/16+t)$. The first bisector is the
$x$-axis. Equating squared distances there gives the corner
$(1-t-8t^2,0)$. Move the third height one binary64 step down, leave it
alone, or move it one step up: $t=-2^{-57},0,2^{-56}$. The corner is
outside, on, then inside the unit circle. All three round to $(1,0)$.

[Attene’s indirect predicates, §4](https://arxiv.org/abs/2105.09772)
substitute the defining geometry for a rounded intersection.
Here [`corner_signs`](../../../src/experimental/fill/hull.rs) keeps the
centre as $(X/D,Y/D)$ from the sites. It rejects collinear sites
($D=0$); otherwise $D^2-X^2-Y^2$ gives the sign for either orientation.
This clears a rational denominator, not the square roots in a bent disk.

**The sphere reader starts after rounding.** Let $u=2^{-1074}$, the least positive binary64 number. From the north pole, the rays $(0,0,-1)$ and $(u,0,-1)$ project to $(0,0)$ and $(u/(\sqrt{1+u^2}+1),0)$. The second ray lies strictly to the right, but its projected $x$ is below $u/2$. Both the rounded coordinate and its rounded residual are zero. No exact sign test on these addresses can recover that distinction.

At reach $u$ neither input has a strictly closer neighbour: the gap is exactly $u$. Submit the two rounded addresses instead and the gap is zero, so both count. The [closest-pair checks](../../../src/closest.rs) also compare the minimum and **each point’s** mark with all pairs on a square grid, a line and a line with three adjacent binary64 coordinates. For each nine-point layout they move one coordinate at a time by one step either way and test just below, at and just above each nearest distance. Replay this finite comparison with `cargo test --locked --offline --lib closest::tests`.

**When does a rounded zero hide a point outside a circle?** [Shewchuk, §§2.1 and 4.3–4.4](https://people.eecs.berkeley.edu/~jrs/papers/robustr.pdf)
refines orientation and incircle determinants until the sign is certain.
The analysis assumes exact rounding in base two and sets overflow and
underflow aside. The [hull](../../../src/experimental/fill/hull.rs) needs
the sign even when no floating expansion can hold the answer.

Take $(1,0),(0,1),(-1,0)$ in that order. Their lifts to $z=x^2+y^2$
lie at height 1. Moving $(0,-1)$ along the tangent to $(t,-1)$ puts it
outside for either sign of nonzero $t$: the hull determinant is $2t^2$.
At $t=2^{-100}$ the rounded height is still 1, but an expansion can keep
the square. At $t=2^{-600}$ even the product and its `mul_add` residual
both round to zero. Every sum of binary64 numbers is a multiple of
$2^{-1074}$, but the determinant is $2^{-1199}$. The wide bound cannot
decide; the expansion flags a
product below $2^{-960}$ and declines too. `Whole` keeps the exponent
separately and distinguishes the positive sign from the tie at $t=0$.
Reverse the first triangle and only the nonzero sign changes.
Replay `cargo test --locked --offline --features experimental --lib a_step_along_the_tangent`.

Each finite nonzero float enters `Whole` as a sign, an odd integer of at most 53 bits and a power of two. Removing the trailing zeros costs no precision. On a bent disk the [exact depth calculation](../../../src/experimental/fill/hull/depth.rs) represents $M=1-k|p|^2/4$ by lowering the power of $k$ by two, not by rounding $k/4$ to a float. It can decide the sign of $A+B\sqrt M$ for $M>0$ by comparing $A^2$ with $MB^2$ when the terms oppose. Each such step removes one root. Evaluating the distance afterwards uses rounded leading digits and roots.

## How much room does one sign take?

For distinct sites $p,q$, set $d=p-q$, $c=d\cdot(p+q)=|p|^2-|q|^2$ and $L=d\cdot d>0$. The closest point of the bisector $2d\cdot x=c$ to the origin is $cd/(2L)$: every other point adds a nonzero vector perpendicular to $d$. Its squared distance is $c^2/(4L)$. Thus $4L-c^2<0$ means a miss, zero means tangency and a positive sign means a chord. Coincident sites would give zero without a tangent.

The [two disk readers](vector-cells.md#which-signs-the-two-disk-readers-share) share the geometry. The count below is for one call to [`disk_support::<Whole>`](../../../src/experimental/fill/hull.rs) on an empty slab.

Every finite binary64 number is a multiple of $2^{-1074}$ with magnitude below $2^{1024}$. On that common grid its magnitude takes at most 2,098 bits. The code keeps a separate power, so counting on the finest possible grid overestimates the space. A limb holds 64 bits. A product reserves the sum of the two operand lengths; a sum or difference reserves the longer **aligned** length plus one limb for carry. Only the used limbs remain charged.

| Operation | Bound on each result | Limbs reserved, counting every call |
|---|---|---:|
| Two differences and two sums of coordinates | 2,099 bits, 33 limbs; each input itself uses one limb before alignment | $4(2+34)$ |
| Two products for $c$ and two squares for $L$ | 4,198 bits on the $2^{-2148}$ grid | $4\cdot66$ |
| Sum each pair, then double $L$ twice | At most 4,201 bits, still 66 limbs | $4\cdot67$ |
| Square $c$ | At most $2\cdot4199=8398$ bits | 132 |
| Subtract from $4L$ | On the $2^{-4296}$ grid, $4L$ takes at most $4201+2148=6349$ bits; the longer operand fits 132 limbs | 133 |

The reservations sum to **941 limbs**, but the slab keeps only the digits used.
The four coordinate sums and differences keep at most 33 limbs each, not 34.
The four additions on the product grid keep at most 66 each, not 67.
Through the last of those additions the reservations total at most 676.
For the remaining square and subtraction all eight unused slots are
available again. The peak is therefore at most $941-4-4=933$ limbs,
including the final carry slot.
This excludes handles and call frames.

To attain the bound, put the largest finite binary64 number in both coordinates of $p$ and $2^{-1074}$ in both of $q$. In finest-grid units each coordinate pair gives $M\pm1$ with $M=2^{2098}-2^{2045}$. Both results keep 33 limbs, and their products and the two squared differences keep 66 each. Neither adding the pairs nor doubling $L$ twice changes that length. The square of $2(M^2-1)$ has 8,394 bits, so it keeps 132 limbs. With $8+4\cdot33+8\cdot66+132=800$ already held, the last request needs 133 more.

Replay the one-limb shortfall and the two sides of tangency with `cargo test --locked --offline --features experimental --lib disk_sign_scratch`.

## What happens when space runs out?

The internal `asked` routine starts a whole-number question on 4,096 `u64` limbs (32 KiB) in its own frame. A result borrows a slice; copying the handle does not copy its digits. A scoped calculation can release its slices together. If a request does not fit, the slab marks itself spent and returns empty slices. `held` discards **the entire answer**, even if the remaining work appears to give a sign. `asked` repeats the question on a heap vector of 16,384 limbs, doubling on further exhaustion. This is not a public caller-supplied buffer or a recoverable allocation failure.

Replay the short-slab and retry checks with `cargo test --release --features experimental --lib -- a_slab_handed_in a_question_past_its_first_slab`. They exercise a circle through nearly coincident points and a sum deliberately longer than the first slab. The latter tests the retry rule, not the frequency of retries in a cover.

## Could this run without the standard library?

The integer operations for a sign that fits its slab need only integer arithmetic and borrowed storage. The reader as shipped needs more. Floating expansions own vectors; the hull stores sites, faces and neighbour lists, and even reading one cell at a time does not make their size independent of the layout. The floating path uses `mul_add` and `sqrt`, and conversion back from whole numbers uses `powi`. A fixed scratch bound for a sign supplies neither those operations nor the layout storage.

The [module](../../../src/experimental/mod.rs) requires `experimental`, which enables `std` in [Cargo.toml](../../../Cargo.toml). Neither `std` alone nor `experimental-grants` alone exposes fill. The [vector trial](vector-cells.md#derivation-and-the-vector-trial) is a test comparison, not another reader to budget for.
