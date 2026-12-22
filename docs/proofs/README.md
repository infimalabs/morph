# Morph kernel guarantees

Start with what the caller has:

- **Weights and one budget:** [round cumulative boundaries](weights.md), then subtract adjacent ends. For a fixed set of ends, [a rank and its `(cell, offset)` address](partition.md#address-bijection-locate-rank) are interchangeable. Run `cargo run --locked --example budgeted_view`: two views conserve the same total but assign its last unit to different cells.
- **Offers over time:** for two recipients, [carry the fractional remainder](credit/grant.md). For a roster, [serve the largest balance](credit/serve.md). If the cost is unknown at the pick, [settle the difference](credit/settle.md) once it is measured. Run `cargo run --locked --example entitlement_resume` to follow the [same balances through a restart and a cancellation](recipes.md#corerecipeentitle--resume-an-account-after-demand-changes).

For signatures use `cargo doc --no-deps --open`. For the limits of each guarantee, follow the links below. [Experimental readers](#experimental-readers) have separate assumptions.

## CORE.TABLE — choose the unit first

Keep the input **before** a lossy read. A proof states what survives; a test checks the implementation on particular inputs. The host still decides when to act.

| Decision | Keep | Limit |
| --- | --- | --- |
| [CORE.SCALE](ratio.md) · Scale a signed quantity in its own unit | Original input and finite log factor | Negating the log undoes the real action, not rounding. Applying it (`std`) preserves signed zero but can refuse an unrepresentable result. |
| [CORE.CUBIC](cubic.md) · Choose the positive root of `r³=1+qr` or its reciprocal | Charge `q` in `[−2,2]` and orientation | Other charges refuse. A rounded factor need not identify the direction. Conversion to log scale needs `std`. |
| [CORE.SPLIT](split.md) · Turn odds into two shares or a signed margin (`std`) | Side order and original weights | Interior margins recover real odds, not absolute weights. Rounding to an endpoint loses the tail. |
| [CORE.CUT](cut.md) · Move a fraction `t` to `1−(1−t)^g` (`std`) | Original cut and power | Cuts outside `[0,1]` refuse. Reciprocal power cannot undo saturation. |
| [CORE.WEIGHTS](weights.md) · Round cumulative shares to whole units | Order, budget and exclusive ends | Require nonnegative weights with positive finite sum. Integer weights round the exact share nearest/even; binary64 rounds the represented cut. Neither recovers the weights. |
| [CORE.PARTITION](partition.md) · Admit whole cells or locate a unit | Same ordered ends and unit; stable labels for owner changes | Descending ends refuse. Empty cells and the final end own nothing. Compare equal totals with one label per cell, including empty ones. |
| [CORE.TURN](turn.md) · Map a `u64` tick to a position, then a rank | Tick for exact phase | Odd steps permute positions; ranking merges them. Zero total gives zero but no address. Spacing does not guarantee service. |
| [CORE.CREDIT.GRANT](credit/grant.md) · Divide each offer between two recipients | Exact carry word, order and unit | From `EVEN`, prefixes round represented entitlement nearest, halves up. Shares floor to a 2⁻⁶⁴ grid. Equal displayed debts can give different next grants. |
| [CORE.CREDIT.SERVE](credit/serve.md) · Pick one recipient per unit | Ordered roster, widths, total, balances and pick | Ties favor the first index. Lag and lead bounds assume zero start, fixed grid and full competition. Invalid grids or overflow refuse unchanged. |
| [CORE.CREDIT.SETTLE](credit/settle.md) · Reserve before the price is known | Same roster and grid, pick, positive reservation and actual cost | Settle once before the next pick. Zero actual cost cancels. Refusal leaves post-pick balances unchanged. |
| [CORE.RING](../../src/ring.rs) · Step in a golden, plastic or heptagon power basis | Integer coefficients, as in the [whole-leaf inventory](../research/recursive/ring/refinements.md#which-masses-can-whole-pale-leaves-supply) | Plastic unit steps check only the result; general products can refuse intermediate `i128` overflow. |
| [CORE.READ](acquisition.md) · Price one reply | Joint losses, total mass, fee in loss units and deadline | Empty axes, zero mass or checked overflow refuse. A tie stops. A quote grants no permission. |
| [SENSE.ALIGN](alignment.md) · Compare paired records | Products for later projections; ordered steps and boundaries for joins | Equal energies need not imply equal peak change or turn. Check the clock, frame and seam. |
| [Line through bands](../math/sensing/fits.md#can-bounded-marker-readings-rule-out-every-line) · Can one line meet all closed bands? | Exact abscissas and ordered bands for the three-index exclusion witness | Reversed bounds refuse. Vertical lines count. A fit is not a forecast; exclusion names no culprit. |
| [Signed determinant](../../src/determinant.rs) · Read oriented volume | Row order and a copy if needed: even refusal may overwrite scratch | Empty gives one, singular gives zero on success. Bad shape or `i128` exhaustion refuses. |
| [Integer laws](../math/representations.md#constructing-a-new-clock-is-not-recharting-the-old-one) (`std`) · Divide or [compose clocks](../../src/polynomial.rs), test return or loss | Ascending `i128` coefficients and block split; nonconstant laws with leading coefficient ±1 | Multiplicity alone does not decide mode loss. For `cadence` and `alias`, `Ok(None)` rules out the event in scope; arithmetic refusal leaves it open. |
| [Point generators](../../src/cover.rs) · Fetch by index or [walk in order](../../src/clocks.rs) (`std`) | Generator, count and rank | Appending changes slot midpoints and can change the walk. Lattice separation does not carry over to the ball. |

### Geometric carriers and permitted compositions

* **Scale, cubic, split, cut: `Cl(1,1)` over the reals.** Take orthogonal vectors `e₊²=1`, `e₋²=−1`; the even rotor for log `x` multiplies the coefficient of `e₊−e₋` by `exp(x)` under sandwich. SCALE reads that null coefficient. CUBIC chooses `x=±ln r` outside the algebra. SPLIT acts on `e₊` at half the log and reads the two null coefficients normalized by their sum. CUT encodes `−ln(1−t)` on the growing ray, then reads `1−exp(−coefficient)` with the endpoint handled separately. Same rotor, different input/output units: a transported quantity is not automatically odds.
* **Weights and partition: measured line `Cl(1,0)`, `e²=1`.** Encode `p e`, read the scalar part of `(p e)e`. WEIGHTS dilates represented cuts by a budget and rounds once; PARTITION translates by integer boundary coordinates on that budget. Only reuse ends with the same unit and order.
* **Turn: `Cl(2,0)`**, unit vector rotated on a circle by an even half-angle rotor. The exact reader is the modular grid index, not a floating angle. Two rotations compose by adding ticks. To enter the measured line, explicitly rank with the intended total; degrees or radians are not slot indices.
* **Grant, serve, settle: `Cl(n,0)`**, grade-one balances in an orthonormal recipient basis, read coordinates in grid units or dot with `Σeᵢ` to read their sum. GRANT uses two opposite carry coordinates on a `2⁶⁴` grid; SERVE and SETTLE translate the same ordered balance vector with the same denominator (scale the pick by its reservation). Equal vector lengths do not identify units, denominators or recipients.

Run `cargo run --locked --offline --example kernel_table`. The [public-call witness](../../examples/kernel_table.rs) checks all ten labeled station/orientation rows against independent readouts, computed by bisecting the cubic on a $2^{-60}$ grid and applying the hyperbolic sandwich; six floating readings per row must agree within $5\times10^{-14}$ absolute error. Allocation, phase, rank, address, pick and both settled balances must agree exactly. **Refused mixture:** a centered margin is a signed imbalance, not the first recipient's share. At even odds the margin is zero and the share is one half. The crate's `compile_fail` example refuses a margin passed directly to `grant`.

### Caller recipes

Recipes add no public operations.

- [Crate example](../../src/lib.rs): one split, fixed ranks versus successive offers. [Caller recipes](recipes.md): byte navigation versus service after demand changes. [Background](../morph.md).
- [Aligned histograms](rulers.md): two cut sets on one sample reveal counts on their common refinement, not moves within a refined interval.
- [Paid read](acquisition.md): the [quote](../../src/paid_read.rs) needs only core; identifying the action in the [example](../../examples/paid_read.rs) uses the experimental reader.

## Experimental readers

- [Three rulers on a ball](frame/README.md): when does a reading refuse? [Replay](../../examples/frame_rulers.rs).
- [One mixed clock](unity.md): six aligned observations can separate entries; more ticks cannot restore a missing origin. Full [rank modulo $2^{61}-1$](../../examples/unity_clock.rs) certifies full rational rank, not conversely.
- [Reader or signal?](bridge.md) [One tagged cross-reading](../../examples/moving_reader.rs) can separate their changes.
- [Cubic dial](dial.md): recover the oriented split at [fixed stations](../../examples/dial_chart.rs).
- [Pump](../math/pump.md#set-the-rest-do-not-mistake-it-for-a-trajectory): a [pole](pump/entry.md) at `x=1, q=3` rules out a finite next landing, not a long-run outcome. Compare [degree](pump/degree.md), [charge](pump/pi.md) at [seven stations](../../examples/pump_pi.rs), or [reversing a tick](pump/swap.md).
- [After a switch](joining.md): [compare](../../examples/joining_return.rs) signed taps, restoring a window and compensating a published forecast.
- [Readiness](advisory.md): [delivery](../../examples/readiness_advisory.rs) and [preparation cost](../research/coordination/readiness.md#what-can-be-issued-without-scheduling-authority) confer no scheduling authority.
- [Mode](mode.md): five designed tapes do not separate pump advice, hysteresis and no change.

Search by [job](../atlas/toolbox.md), [card](../atlas/README.md#how-to-read-a-card) or [composition](../atlas/README.md#worked-compositions). The cards also appear in `morph::experimental::atlas`.
