# Weights: where rounding happens

[`Weights`](../../src/split.rs) borrows ordered weights. `cuts()` normalizes them in binary64; `ends(N)` takes those **represented cuts** as its exact inputs. The half-unit guarantee begins at the second step, not the first.

For `u64` weights (including the golden and plastic presets), [`IntegerWeights::ends`](#integer-weights) rounds the **original rational boundaries**. Choose the input representation before asking who owns a unit: both paths conserve the budget.

**Card `CORE.WEIGHTS`.** [Public calls and rustdoc](../../src/split.rs): `of(&[f64]) -> Option<Weights>`, `cuts()` yields `f64`, `ends(T: u64)` yields `u64` in the caller's unit. [CORE.SPLIT](split.md) can supply ordered shares as weights. Preserve the host's order and budget; pass the ends to [CORE.PARTITION](partition.md) for exact addresses. An end labels a boundary, not a retained weight: `[1,1]` and `[2,2]` have the same cuts and ends at every budget.

## Who owns unit 7?

Of 16 units numbered from zero, **unit 7 moves from A to B** when A’s weight changes from the [plastic number](cubic.md#statement) $\rho$ to $1/\rho$ and B’s stays at 1. For weights $w:1$, round $16w/(w+1)$ to get the first unit of B.

| A’s weight | Boundary before rounding | Exclusive ends | Address of unit 7 |
| --- | ---: | --- | --- |
| $\rho$ | 9.117… | `[9, 16]` | A, offset 7 |
| $1/\rho$ | 6.882… | `[7, 16]` | B, offset 0 |

Recover the unit by adding the offset to the start of its part **using the same [ordered ends](partition.md#address-bijection-locate-rank)**. B at offset 0 would mean unit 9 in the first row. Neither row has a unit 16. With equal weights and just one unit, the boundary $1/2$ rounds to even, giving `[0, 1]`: A is empty and B owns unit 0.

Run `cargo run --locked --offline --example kernel_table`. In the two rows starting with charge `1`, the fifth field gives the first end. The [example](../../examples/kernel_table.rs) looks up unit 1; use those ends to locate unit 7 by hand.

## Integer weights

For budget $N$, total weight $W>0$ and prefix weight $s$, [`IntegerWeights::ends`](../../src/split/integer.rs) emits the nearest integer to $Ns/W$, ties to even. Three equal weights at budget ten give ends `[3, 7, 10]`, hence widths `[3, 4, 3]`. Rounding each width separately would lose a unit. A zero weight repeats an end, the last end is $N$, and even a zero budget is valid. Only an empty or all-zero list is refused.

**Why it fits.** Keep the quotient and remainder of $Ns/W$. For the next weight $w$, add the quotient and remainder of $Nw/W$, carrying one unit if the combined remainder reaches $W$. Each product multiplies just two `u64` words, even when the *scaled prefix* would overflow `u128`. A `u64` slice on a 64-bit target has fewer than $2^{60}$ elements, so $W$ and twice a remainder fit in `u128`. Round only the emitted end: for quotient $q$ and remainder $r$, round up when $2r>W$, or when $2r=W$ and $q$ is odd. Validation and iteration use constant auxiliary space.

**Which budgets need no rounding?** Let $h$ be the greatest common divisor of the weights. The least positive budget is $W/h$; every multiple works, including zero. Indeed all boundaries are integral exactly when their differences $Nw_i/W$ are integral. This requires $W$ to divide every $Nw_i$, equivalently their gcd $Nh$. For a given budget, test the individual products in `u128`, not a scaled prefix. A zero weight imposes no constraint.

The [eight-owner example](../math/partitions.md#when-does-grouping-hide-rounding-or-movement) needs twice the budget to make each width exact as it does for two grouped widths.

The test concerns the **supplied integers**. For [the stored plastic weights](#default-integer-weights-golden-plastic) the first weight is odd and $W=2^{64}$, so no positive `u64` budget makes every end exact. The rounded ends can still agree with those obtained by rounding the irrational cuts directly.

**Check.** `cargo test --locked --example budgeted_view` compares every small end with the [nearest even-tied grid point](../../examples/budgeted_view.rs) and exercises maximum weights and budget. The [last-unit example](partition.md#when-the-caller-supplies-integer-weights) shows where this choice changes the owner.

## Normalization: `of`, `cuts`

### Statement

`of` accepts exactly slices of finite nonnegative binary64 weights with a positive finite **computed** sum. For an accepted slice of length $n$, write $c_0=0$ and $c_i$ for the cut after the first $i$ weights. Then $0=c_0\le c_1\le\cdots\le c_n=1$. A zero weight repeats the preceding cut, including the implicit zero. `of` validates once in $O(n)$ time; `cuts` streams one edge per weight with constant auxiliary space.

### Proof

Let $s_0=0$ and $s_i=\operatorname{fl}(s_{i-1}+w_i)$, where $\operatorname{fl}$ is binary64 rounding. A negative or nonfinite weight fails the per-element test. An empty or all-zero input gives a zero total; overflow gives an infinite total. Both fail the final test. Otherwise the stored denominator is $s_n>0$. `cuts` starts from the same zero and repeats the additions in the same order over the borrowed slice, so it visits the same $s_i$. Rounding is monotone and fixes representable values: since $w_i\ge0$, $s_i\ge s_{i-1}$, with equality for $w_i=0$. Division by the same positive denominator followed by rounding preserves order, and $s_n/s_n=1$ exactly.

### What it does not say

A positive weight need not move its cut. For instance, adding $1$ to $2^{53}$ rounds back to $2^{53}$: weights $[2^{53},1]$ give cuts $[1,1]$. Reordering weights, resumming subgroups, or trying to recover weights from normalized cuts is not an inverse operation.

Even exactly proportional inputs can give different represented cuts. Let $N=2^{53}$ and use $N$ units. Weights $[N,1]$ sum to $N$ in binary64; $[3N,3]$ sum to $3N+4$. The first cut is respectively $1$ and $1-2^{-53}$, so the last unit moves from the first cell to the second. The [integer path](#integer-weights) gives ends $[N-1,N]$ for both lists: the common factor cancels before rounding.

### Pinned by

[`weights_cut_one_whole_in_order`](../../src/split.rs) covers rejected inputs, overflow, zero-width parts and a rounded sum. For two named ratios it checks the first cut against the odds share with absolute error at most $2^{-52}$; it does not assert bitwise equality for arbitrary weights.

## Whole-unit boundaries: `ends`

### Statement

For each cut $c_i$ and any `u64` budget $N$, the exclusive end is $E_i=R(Nc_i)$, with the product taken **exactly** and $R$ rounding to nearest integer, ties to even. Let $E_0=0$. Then $|E_i-Nc_i|\le 1/2$, the ends are nondecreasing, and $E_n=N$. The integer widths $E_i-E_{i-1}$ sum to $N$; each differs from $N(c_i-c_{i-1})$ by at most one unit. No per-boundary allocation or conversion of $N$ to binary64 is needed.

### Proof

At $c=1$ return $N$. For $0\le c<2^{-65}$, even $N=2^{64}-1$ gives $Nc<1/2$, so return zero; this includes subnormals. Every remaining cut is a normal binary64 value $c=m/2^s$ with $2^{52}\le m<2^{53}$ and $53\le s\le117$. The integer product $P=Nm<2^{117}$ fits in `u128`. Let $q=\lfloor P/2^s\rfloor$. Compare $P$ to $q2^s+2^{s-1}$: below gives $q$, above gives $q+1$, equality gives the even one. This is precisely $R(Nc)$; the comparison threshold also fits in `u128`. Since $Nc\le N$ and $N$ is itself an integer, the result never exceeds $N$.

Nearest-even rounding is nondecreasing: consecutive integers meet at their half-integer boundary, and each tie belongs to exactly one neighbor. Thus repeated cuts give repeated ends. The widths telescope to $E_n-E_0=N$, including $N=0$. Writing $\epsilon_i=E_i-Nc_i$, the width error is $\epsilon_i-\epsilon_{i-1}$, whose absolute value is at most $1$.

**Measured-line derivation.** Use $\mathrm{Cl}_{\mathbb Q}(1,0)$ with oriented unit basis $e$, $e^2=1$. Embed the represented binary64 cut exactly as $c_i e$ (grade one). Dilate by the supplied $N$ and read the coefficient: $\langle(Nc_i e)e\rangle_0=Nc_i$. The unrounded width vector is the difference of adjacent dilated points. Only the **external** nearest-even quantizer turns their boundary coefficients into whole units; round the boundaries, not each width. Thus encoding and reading gives precisely the argument of $R$ above for every accepted slice and budget. Monotonicity of $R$, $R(N)=N$, and its half-unit cells prove the three endpoint guarantees, including repeated cuts and zero budget.

### What it does not say

Weights $[3,19]$ at budget $55$ have ideal first end $R(7.5)=8$; the represented $3/22$ is slightly smaller, so `ends` returns $7$. Conversely, the represented $5/6$ is above the ideal value: at budget $3$ the first end is $3$, not the even neighbor $2$ of the ideal tie. Neither is an error in the integer quantizer. This is one frozen budget, not a bound on cumulative service across repeated grants.

At budget one, `[2,1,2]` gives root ends `[0,1,1]`: B owns the unit. Grouping A and B by the same ends preserves B's width $1-0$. Re-rounding A:B as 2:1 inside their rounded one-unit budget gives it to A. This is a change of allocation rule, not a coordinate change.

**When to use the geometric mean.** If 1 and 9 are two equally trusted positive estimates of the *same odds*, minimizing worst absolute log error places $g$ at equal ratios $g/1=9/g$, hence $g=3$. As odds against one, that midpoint allocates 75 of 100 units. If 1 and 9 are concurrent demands in the same unit, they total 10; replacing both by 3 loses four. A legitimate zero weight also has no finite log midpoint. Choose the observable before forming weights; `Weights` never chooses a mean. The [mean comparison](../../examples/which_mean.rs) and [common-dial example](../research/recursive/common-dial.md) distinguish pooling shares, averaging odds and combining multiplicative errors.

Uncertain weights pose a different question. With one unit and weights $([1,4],0.1,2)$ the middle cell can own the unit when the first weight is $2$, but not at either extreme. The [possible-owner derivation and index](../research/handbook/scales.md#index-the-possible-owners-not-a-nominal-partition) establish the feasible set under independently variable continuous bounds, not a probability for any owner. Once ends are fixed, [partition navigation](partition.md) is exact.

### Pinned by

[`ends_round_the_represented_cut_once` and `ends_conserve_whole_units`](../../src/split.rs) exercise both examples, true half ties of both parities, the $2^{-65}$ cutoff, empty cells, zero budget and full-width totals. The randomized oracle draws 2,000 cases with power-of-two weight sums and checks the half-unit bound; that finite check is not the all-input proof above.

`represented_ends_match_nearest_rational_grid_point` searches for the closest whole unit (then even parity) for every nonzero list of 1–4 weights from 0–3, budgets 0–12. `rounding_a_parent_again_moves_the_pixel` pins the regrouping above.

Run `cargo run --locked --offline --example which_mean`. For reciprocal odds 2 and ½, the `two` row gives **50** of 100 slots by pooling shares, **56** by averaging odds arithmetically and **50** by averaging log odds.

## Default integer weights: `GOLDEN`, `PLASTIC`

### Statement

[`split::GOLDEN` and `split::PLASTIC`](../../src/split/integer.rs) are plain ordered `u64` lists, each summing to the common denominator $2^{64}$. Pass either to `IntegerWeights::of` exactly as equal or measured weights are passed. Nothing selects them, and any explicit list replaces them. `GOLDEN` is $(1/\varphi,1/\varphi^2)$; its edge is the integer nearest $2^{64}/\varphi$. The [turn](turn.md) multiplier is the nearest *odd* integer, one less. `PLASTIC` is $(t^3,t^4,t^5)$ with $t=1/\rho$ and $\rho^3=\rho+1$. Dividing that equation by $\rho^3$ gives $t^2+t^3=1$, so the three parts sum to one and the two cumulative edges are $t^3$ and $t^3+t^4=t$. Each stored edge is the integer nearest $2^{64}$ times its ideal edge; the stored weights are differences of stored edges.

Representation and quantization are separate errors. Let $\delta$ be the absolute error of a stored edge relative to $2^{64}c$, in grid units. The certified upper bounds are $0.049$ for the golden edge and $0.172$, $0.263$ for the two plastic edges. At budget $N<2^{64}$ the error before `ends` rounds to nearest/even is $\delta N/2^{64}<0.27$ budget units. A represented end can differ from the ideally rounded end by at most one unit, and only if $Nc$ is within $\delta N/2^{64}$ of a half-integer. At $N\le2^{32}$ that distance is under $10^{-10}$ of a unit.

### When two ratios give the same addresses

[`Partition::locate`](partition.md) reads only the ends. Two lists that round to the same ends at a budget build the same partition and give every rank the same cell and offset. This holds for a preset and its irrational ideal and for two slightly different measurements. A representation error matters only where it moves an end.

**Every `u32` budget gives the ideal partition for both presets.** The first
exceptions are below. Each moves one rank; cells and ranks start at zero.

| Edge | First budget | Rank | Cell (installed → ideal) |
| --- | ---: | ---: | --- |
| $t$ | 4,717,252,593 | 3,560,948,628 | 2 → 1 |
| $t^3$ | 17,830,580,589 | 7,669,997,357 | 1 → 0 |
| $1/\varphi$ | 22,768,774,562 | 14,071,876,561 | 0 → 1 |

For rank $r$ to cross, the two rates **doubled** must straddle
$(2r+1)/N$. At equality the stored end rounds up just when $r$ is odd.
Search as for the [first grant mismatch](../../examples/grant_words.rs),
starting with $0/1,1/0$. Between neighbours $a/b,c/d$ with $bc-ad=1$,
the mediant $(a+c)/(b+d)$ has least denominator: every interior integer
pair is a positive integer combination of the two columns by matrix
inversion. Inserting the mediant preserves that determinant.

Keep each side containing a rate until its least denominator cannot
improve the answer. An even numerator never marks a half unit, even at
multiples. At the first plastic edge the simplest separator is
$14243794514/16556402443$: both sides still need checking. Each parent
has odd numerator by the determinant, so adding the even separator to
either repeatedly gives only odd candidates. An odd numerator at an
agreeing tie flips rounding at the triple, the next
odd multiple. `first_rank_to_cross_each_preset_edge` compares mediants
by the signs of $\varphi-1$, $\rho^2-\rho$ and $\rho^2-1$ after scaling
and subtracting the numerator. It checks both owners against exact
polynomial rounding and compares the search with exhaustive splits on
smaller grids.

### Grouping and order

Order is part of the value: both presets put the larger part first. Grouping the last two plastic parts gives the binary split $(t^3,t^2)\approx(0.430,0.570)$; grouping the first two gives $(t,t^5)\approx(0.755,0.245)$. Neither ideal cut is golden $(0.618,0.382)$, but their whole-unit ends can coincide: for a budget of one, the golden cut and the second plastic cut both round to one.

**Grouping keeps ends.** `ends` rounds each cumulative edge on its own, so summing adjacent weights keeps exactly the ends at the remaining boundaries: `[PLASTIC[0]+PLASTIC[1], PLASTIC[2]]` gives the second and last `PLASTIC` ends at every budget. Rounding a sub-ratio inside a rounded cell is a different rule. A host can therefore grant two parts now and [add the third later](../research/handbook/capacity.md#when-a-third-owner-arrives-late) with no new interface. `GOLDEN` has no installed triple; a third after it means choosing local weights.

### What it does not say

These are defaults for when nothing has been measured. Neither ratio is claimed to divide better than equal or measured weights; the [ratio record](../research/ratio-record.md) keeps that evidence.

### Pinned by

`presets_round_each_ideal_cumulative_edge` in [`src/split/integer.rs`](../../src/split/integer.rs) certifies each stored edge's offset from its ideal edge to a thousandth of a grid unit, without calling `IntegerWeights`. It evaluates the edge polynomial at the bracketing points in exact 256-bit integers: $c^2+c-1$ for $1/\varphi$, $c^3-2c^2+3c-1$ for $t^3$ and $c^3+c^2-1$ for $t$. `presets_equal_and_custom_weights_share_one_entry_point` sends both presets, equal weights and a custom list with a zero through `IntegerWeights::of` at budgets 0–4096, $2^{32}$, $2^{64}-4$ and $2^{64}-1$; every budget is conserved, and at budget one the presets leave whole cells empty. `represented_ends_leave_ideal_ends_only_beside_a_half_unit` finds every represented end equal to the ideal end through budget 4096, and at most one unit away over the top 64 budgets. It pins one witness each: the golden end at $2^{64}-4$ and the second plastic end at $2^{64}-1$ are one unit from the ideal ends.

`grouped_plastic_ends_are_installed_ends` in [`examples/nested_slots/late.rs`](../../examples/nested_slots/late.rs) checks both groupings at budgets 0–4096 and the top 64 budgets.

## The sign of a plastic integer

**Which side of half a unit?** At budget $N=2^{64}-1$ the second stored plastic end $k$ is one short of the ideally rounded end. With $t=1/\rho=\rho^2-1$, test $2Nt-j$ as `Plastic([-2*N-j, 0, 2*N])` in `i128`. Its sign is positive at $j=2k+1$ and negative at $2k+3$. The norm calculation overflows at the first test. [`Plastic::signum`](../../src/ring.rs) still settles both, independently of the [wide polynomial check](../../src/split/integer.rs) above. Use the stored end for an installed partition.

**A rounded value is not a sign test.** For golden, the element
$-F_{n+1}+F_n\varphi=-(1-\varphi)^n$ is positive at $n=79$ and
negative at $n=80$ even where binary64 cancels. For plastic, evaluate
$x^3-x-1$ at $45/34$ and $4/3$ to bracket $\rho$; the squares of
these bounds lie strictly between $7/4$ and $2$. Thus $4\rho^2-7$
is positive and $4\rho^2-8$ is negative. Keep the exact `signum` for
an admitted vector. For either ring, `i128::MIN` and `1` as constant
terms both have defined signs, but forming their difference as
`i128::MIN - 1` must be refused.

**Why three words suffice.** Write the coefficients in recurrence order: $X(r)=x+yr^2+zr$. The shift $T(x,y,z)=(y,z,x+y)$ multiplies the reading by $r$ at every root of $r^3=r+1$. At the positive root it preserves sign. Stop when all entries are nonnegative or all nonpositive; only the zero triple gives zero.

If $x+y$ overflows before stopping, $x,y$ have the same sign and $z$ the opposite. Put $u=y+z$, $v=x+u$, $w=v+y$. The third shift is $(x+y,u,v)$, the fourth $(u,v,w)$. The first addition for $u$ fits. If $u$ is zero or agrees with $y$, the third shift settles the sign. Otherwise $v$ fits by cancellation. If $w$ overflows it agrees with $v$ and $y$, and $|\rho w|>|u|$; otherwise continue from the fourth shift.

**Bound.** For a nonzero triple let $M=2^{127}$. The first entry after $n$ shifts is
$$x_n=\sum_{r^3=r+1}\frac{r^n X(r)}{3+2r},$$
since the left and right eigenvectors $(1,r^2,r)$ and $(1,r,r^2)$ pair to $3+2r$. At either complex root $\beta$, $|\beta|=\rho^{-1/2}$, so $|X(\beta)|<3M$ and $|3+2\beta|>1$. The norm $X(\rho)|X(\beta)|^2$ is a nonzero integer by irreducibility. Thus the real term has magnitude greater than $\rho^n/(54M^2)$, while the other two together contribute less than $6M\rho^{-n/2}$. Since $\rho^3=1+\rho>2$, for $n\ge780$ we have $\rho^{3n/2}>2^{390}>324M^3$. Hence $x_n,x_{n+1},x_{n+2}$ all have the required sign by then. Each update advances at least one shift.
