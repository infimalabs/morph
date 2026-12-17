# Morph

Morph is built for **the reality of change mixed with the tenacity of persistence**. A [worker pool](examples/thread-pool.md#follow-a-surge-and-recovery) can grow and shrink as demand changes. A [divided budget](proofs/weights.md) still adds up, and if you keep its boundaries you can [trace each unit back to its place](proofs/partition.md). This guide asks what each change preserves, and what you need to keep yourself.

The project name **Morph** describes a change of form. A host can change scale by any positive factor. A [morphic number](research/handbook/arithmetic.md#arithmetic) is more specific: it exceeds one, and the sum and difference of adjacent powers are themselves powers on the same integer grid.

A ratio can scale a quantity through time or divide a whole among children. Before treating two results as the same, name the reads and actions you promise. **Fold two states together only if their promised outputs agree now and every allowed next step leaves them in the same relation.** A new read, action or clock changes the test. If two possible states then require different actions, keep their difference or buy a reading that separates them. Otherwise refuse that action. Knowing enough to act is not necessarily knowing which original state you had.

One ball gives three different questions. **Which odds does the geometry select?** In the [aperture experiment](research/recursive/ring/ball.md#golden-on-the-skin-and-plastic-in-the-core-of-the-same-3-ball), widen a circle on a flat screen until the projected mass inside equals the screen area outside it. Skin selects golden odds and bulk selects plastic odds, at different apertures. **Can one cut meet both quotas?** The [curved split](research/recursive/ring/ball.md#give-every-physical-piece-its-golden-exterior-and-plastic-bulk) takes those odds as inputs, assigning both shares to the same child. **What can an observer recover?** The [address camera](#camera) records ordered branch choices under a [known cut](research/handbook/cameras.md#camera-model). A [finite prefix](research/handbook/cameras.md#try-one-point-at-four-depths) gives a distribution of possible radii, not an exact radius. [What is one more branch worth?](research/handbook/cameras.md#when-is-one-branch-worth-reading)

The [marked-clock tests](../examples/pump_entry/unity_lock.rs) give a first separating read. Two E9 states differing by the null root give identical pairings through every native tick. Lift them into E10 and read the new tip after one tick: the coordinates differ by one. The forms nest; the ticks are not interchangeable. Reducing a scalar law to a certified divisor **inside** E9 is a different operation. Likewise, the [40 Witting rays](../examples/pump_entry/salem/fold.rs) preserve the phase-blind E8 tick, not the sign of a root or a new physical law.

Sharing work need not erase either history. In the [nested balances replay](research/handbook/capacity.md#fold-a-transition-without-erasing-either-bill), a common increment is applied once while each balance keeps its difference and its own bill. Parity alone fails at the first signed pickup. By contrast, dropping a reserve from a menu can change the next decision: the [August build-up policy](research/recursive/reserves.md#can-the-menu-size-itself) beat the five stations on that stream but regressed on Google, so stock stayed. [Withholding a forecast](examples/session.md) is not a correct prediction either.

Does starting with the full reference pay? In the [calibration replay](math/ladder/growth.md#what-does-a-full-start-buy), full-first and staged readers recovered from the hidden lift at the same origin; after setup and replay, staging cost slightly less. On the degree-two divisor tape full-first acted one origin earlier but spent more to do so. Neither result selects a starting rank for a live host.

## Reading routes

Start with the [development program](program.md) for the path from one scalar to a network. The [research map](research.md) traces each curiosity to its derivation, measurement, or open question. The [contributions ledger](contributions.md) gives the precedents and scope of the public claims.

| Purpose | Route through the mathematics |
| --- | --- |
| Follow one piece of information and see who remembers it | [Measured transport](research/handbook/transport.md#reversible-transport), [Occupied neighbors](research/handbook/transport.md#connected-balls), [Two points and a third equator](research/handbook/transport.md#multiple-equators), [Which reading distinguishes opposite depths?](research/recursive/view-heartbeat.md#walk-the-two-points) |
| Reconstruct the project from first principles | [Terms](#definitions), [Scale calculus](research/handbook/scales.md#kernel), [Two cameras](research/handbook/cameras.md#camera-model), [Counterexperiments](research/handbook/cameras.md#controls) |
| Choose whole-unit shares that can change without overflowing the grant balances | [Exact grid limits and first refusal](research/handbook/grants.md#which-grids-never-refuse) |
| Determine how much radius a camera keeps | [Posterior recovery](research/handbook/cameras.md#inference), [Finite pixels](research/handbook/cameras.md#pixels), [Optimal profiles](research/handbook/cameras.md#optimal) |
| Test what the numbers themselves force | [Annotated identities](research/identities/README.md), [Pisot endpoints](research/handbook/scales.md#pisot), [Integer-power closure](research/handbook/arithmetic.md#arithmetic), [Prescribed and measured dimensions](research/phase/README.md#dimensions-one-can-prescribe-or-measure), [Real and finite places](research/recursive/gamma-and-places.md#where-π-enters-at-the-real-place) |
| Investigate projected rings, rotations and the three-sphere | [What a quaternion ray forgets](research/recursive/README.md#what-projectivizing-would-throw-away), [One arrow versus a whole frame](research/cameras/half-turns.md#one-half-turn-aims-an-arrow-two-orient-a-frame), [Ring alignments](research/cameras/paired-turns.md#what-do-the-scaled-orbits-measure), [Exact returns](research/cameras/paired-turns.md#azimuth-closure) |
| Decide what a new construction predicts | [One cubic, three readings](#one-cubic-three-readings), [Map and loss](research/handbook/scales.md#maps) |
| Reproduce a result | [Rust kernel](../src/lib.rs), [Worked replays](examples/README.md), [Replay recordings](README.md#replay-recordings) |

### One cubic, three readings

Let $\rho^3=\rho+1$, with $\rho>1$. Write triples as columns. **The [plastic clock](math/recurrences/steps.md#what-can-forward-switches-undo) and the box take the same step $T$. Multiplication by $\rho$ in the power basis takes the transpose $M=T^\top$.**

| What the triple holds | Why it moves | What follows |
| --- | --- | --- |
| [Coefficients](research/cameras/cubic-meanings.md#a-three-coordinate-arithmetic-transformation) of $a+b\rho+c\rho^2$ | Multiply by $\rho$ and carry $c\rho^3=c+c\rho$ | $M(a,b,c)=(c,a+c,b)$. Both maps have determinant one and integer inverses. |
| [Message counts](research/recursive/renewal.md#which-clock-does-a-recursion-use) at three consecutive finish times, oldest first | One symbol lasts two ticks, the other three. Removing the last symbol gives $a+b$ completions next tick. | $T(a,b,c)=(b,c,a+b)$. The empty message starts the count at $(1,0,1)$. The growth factor per tick satisfies $\rho^{-2}+\rho^{-3}=1$. |
| [Positive side lengths](research/cameras/beyond-the-ball.md#a-slab-that-selects-the-cubic) | Add a slab of thickness $b$ to side $a$ and cycle the axes | $T(a,b,c)=r(a,b,c)$ requires proportions $1:r:r^2$ and $r^3=1+r$. The similar box grows in volume by $\rho^3$. |

Try $(1,2,3)$. As coefficients it becomes $(3,4,2)$. As a clock it becomes $(2,3,3)$. To follow the same clock in the power basis, [convert the readings](math/recurrences/rulers.md#plastics-cubic-cassini-identity) first: $C(a,b,c)=(c-a,b,a)$ gives $CT=MC$.

The box with sides $(1,2,3)$ grows from volume $6$ to $2\cdot3\cdot3=18$. What $\det T=1$ preserves is the volume of a **set of triples in length space**, not the product of one triple’s entries.

Two more tests of what a map preserves:

- **Points or labels?** [Stereography](research/cameras/algebra-atlas.md#several-ways-seven-can-occur) recovers each nonpole point; a phase quotient forgets a whole circle. Two [placements of the same nine labels](research/cameras/algebra-atlas.md#can-the-nine-scalar-actions-supply-the-sphere-and-its-pole) both recover the labels but put eight versus two on the equator.
- **Volume or surface?** [Stretching the ball](research/cameras/beyond-the-ball.md#a-spheroid-exposes-two-failures-of-a-direct-transplant) carries volume fractions, not ordinary surface fractions. In a [hyperbolic ball](research/cameras/curved-ball.md#what-the-rule-selects), a tube and the fibers over a disk give different odds where one flat cylinder sufficed.

### Checking reciprocal odds on three pieces

Both constructions use `A | B+C`, giving B the opposite side from A in the second split. Counts on a designed grid of odds are not convincing evidence for a physical sensor.

- **Can the ball realize both measures?** `cargo test --locked --offline --example oriented_shells` checks all 81 surface/bulk pairs: 36 cannot be realized by the original shell profile. Golden surface with reciprocal plastic bulk would need 113.35% shell coverage at the center; a different interior curve realizes the same shares. [Construction, all-depth proof and observer test](research/recursive/oriented-shells.md)
- **When does a moving mark return?** Of the four cuts made with golden and plastic odds and their reciprocals, only reciprocal golden gives every mark a first return of two or three laps under the fixed-cut `ABC → CBA` exchange. The [final-mark benchmark](research/phase/reciprocal-rims.md#can-the-exact-return-save-computation) checks the actual integer endpoints: with two strictly interior cuts $e_1<e_2$ on $N$ slots, the shortcut requires $e_2=2(N-e_1)$. Rounding the reciprocal golden cut can break that relation; other cuts can satisfy it. Reversibility is not a speed or energy bound.

### Checking a long clock without expanding its law

[`alias` and `stride`](math/representations.md#time-a-long-clock-decision) answer different questions. Two quadratic clocks can share the same full two-tick law while only one loses a mode. On a 21,621,600-tick rank-five clock, the merged factor still fits when checked construction of the full law refuses. The linked replay checks both results and times the matched quadratic decisions; the long-clock refusal is not a speed ratio.

[`cadence`](../src/polynomial.rs) asks a third question: what is the first positive tick within the horizon at which every state equals its starting state times the same nonzero integer? It checks possible orders of root ratios instead of expanding one remainder per tick. On a degree-$d$ law a ratio of exact order $m$ has $\varphi(m)\le\max(d,\lfloor d^2/4\rfloor)$ ([bound and sources](math/representations.md#constructing-a-new-clock-is-not-recharting-the-old-one)); the horizon can shorten the search. The golden law has no scalar return even though its remainders grow beyond `i128`. The [horizon test](../src/polynomial/cadence_tests.rs), `horizon_does_not_create_a_return_or_require_a_larger_scale`, checks that law at one million ticks and other laws at `usize::MAX`.

<a id="definitions"></a>
## Terms that carry the argument

| Term | Meaning here | Observable consequence |
| --- | --- | --- |
| Whole | A quantity with a specified additive measure and a unit | Child shares can be summed in that unit |
| Unity | The multiplicative identity for a named scale movement | Applying it fixes the quantity; a record of dwelling can still cost time |
| Scale | A positive, dimensionless factor $m$ acting on a named quantity | Two consecutive factors multiply |
| Log scale | $\ell=\ln m$ | Consecutive movements add, reversal changes sign |
| Charge | A coordinate $q$ selecting a positive solution to $r^3=1+qr$ | Varying it continuously varies the factor |
| Orientation | Choice of the forward factor $r$ or its reciprocal at the same charge | Reversal stays available within the declared charge range |
| Fraction of a step | A fraction $t$ of one specified movement | A child step applies $m^t$ |
| Tempo | Fraction of a step elapsed per host interval | Waking, retrying, or adding a wrapper does not advance the clock automatically |
| Allocation | Nonnegative commitments summing to a parent's available amount | Unspent resources can be reassigned without rewriting actual expenditure |
| Address | An ordered finite or infinite sequence of labeled child choices | The same counts can describe different paths |
| Measure | A rule assigning consistent mass to sets | Surface, volume, probability and squared length each require a named rule |
| Metric | A rule for distance | Choosing a different diameter law can change Hausdorff dimension on the same addresses |
| Dimension | A named scaling exponent of a set or measure with a specified metric | An ambient dimension, a local mass exponent and a spectral pole answer different questions |
| Observable | Information an instrument or host actually receives | A pixel, a prefix and an exact real coordinate support different inferences |
| <a id="camera"></a>Camera | A fixed rule mapping a point in the ball to a visible output. The radial camera shows its direction; the address camera shows where its ordered branch choices land on the surface. | Compare how much of the point’s depth can be recovered from that output alone. |
| Posterior | The conditional distribution of an unknown given observations and a prior | Reading a finite address produces a distribution over radii |
| Percentile coordinate | $F(r)$, the fraction of a specific population at or below $r$ | A normalized radius threshold and a normalized demand threshold can share one coordinate |
| Quantile | $F^{-1}(p)$, the smallest value whose cumulative probability reaches $p$ for $0<p<1$ | The same quantile level in two populations can mean different absolute costs |
| Morphic number | Here, $r>1$ with $r+1=r^k$ and $r-1=r^{-j}$ for positive integers $k,j$ | Neighboring scales can be added and subtracted on the same integer power grid |
| Phase | The angle of a complex multiplier, or a separately specified rotational state | Multiplying planar factors adds angles modulo a full turn |
| Projectivization | Identifying nonzero scalar multiples of a representative | It can preserve orientation data while discarding magnitude |
| Place | An equivalence class of absolute values on a field | Real and prime-indexed measurements can distinguish different properties of one number |

**Notation and units.** All unqualified logarithms and exponential coordinates in this dossier use the natural logarithm. Entropy and relative entropy computed with $\ln$ are in **nats**. Divide by $\ln 2$ to report **bits**. A count of binary choices is a count, even when its entropy is below one bit per choice. A factor of $2\pi$ in an angular frequency assumes radians. A dimension written as entropy divided by a mean log contraction is unchanged by a consistent change of log base. The numerical implementations use natural logs for these calculations, including the conversion for bit-valued tables. Base-ten notation for a printed number does not change the underlying logarithm.
