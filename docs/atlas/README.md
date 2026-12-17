# Atlas of mechanisms

With record ends 3, 5 and 6, byte 4 is in record 1 at offset 1 (zero-based).
[CORE.PARTITION][partition-card] recovers the byte number and refuses byte 6.
The cards ship with the library archive; enable the `experimental` Cargo
feature to read them offline in `morph::experimental::atlas`. The toolbox,
some linked evidence, and the executable checks need the
[matching source checkout](https://github.com/infimalabs/morph/blob/HEAD/README.md#full-source-checkout). There,
find a card in the [toolbox by job][toolbox] and [run its check](#run-it).

## Run it

From the matching checkout root, **check one card**:

```sh
cargo run --locked --offline --features experimental --example atlas -- --card CORE.PARTITION
```

This prints the card and runs its witness under **Checked now**. The example
is checkout-only. Run it with no card ID to check every card and composition:

```sh
cargo run --locked --offline --features experimental --example atlas
```

The full run also checks for one toolbox route per card and
[coverage of the proof pages](#proof-pages). Both modes check paths and
headings in Witness and Evidence, not the equations they point to.
Backticked paths start at the repository root; relative links at the card.

## How to read a card

[Kernel][core] · [Local][local] · [Host][host] · [Sensing][sense] ·
[Frame and bridge][frame] · [Dial][dial] · [Harmonic][harm]

- **Arrow** classifies the map; **Information** says what it keeps, loses, buys or carries.
- **Status** scopes the claim. **Plain** gives the map, domain and units; **GA** gives the chart, grades and readout.
- **Compose** specifies when chaining, inversion or averaging works.
- **Witness** names the executable check and its refusal; **Evidence** points to the full argument.

A card's **Status** uses five terms:

- **proved**: follows by the derivation given or cited, for every input in the stated domain.
- **float bound**: holds in binary64 arithmetic within the stated tolerance or range.
- **finite outcome**: what a recorded run or comparison showed, and no more.
- **open**: not established; nothing is built on it.
- **refuted**: shown false, with the counterexample.

## Charts

The GA witnesses compare selected cases in the same coordinates as the
ordinary calculation, using the small algebra in `examples/atlas/ga.rs`.
**Witness** says what ran; **Evidence** supports the general claim. The
algebra in the example uses binary64, not exact real arithmetic. Four
charts cover almost every card. A sandwich R·v·R̃ applies a versor R
to a vector v, where R̃ is R with its factors reversed.

- **H**, for ratios. Two basis vectors with e₁² = 1 and e₂² = −1, and B = e₁e₂ with B² = 1. A ratio with log x is boost(x) = cosh(x/2) + B·sinh(x/2). The vectors n₋ = e₁ − e₂ and n₊ = e₁ + e₂ have zero square; the sandwich by boost(x) multiplies n₋ by eˣ and n₊ by e⁻ˣ. Composing ratios multiplies boosts and adds logs.
- **L**, for shifts. Two basis vectors with e₀² = 0 and e₁² = 1. The point at x is e₁ + x·e₀ and a shift by a is translator(a) = 1 + (a/2)·e₀e₁. Composing shifts multiplies translators and adds amounts.
- **P**, for turns. The ordinary plane with e₁² = e₂² = 1. A turn by θ, counterclockwise, is rotor(θ) = cos(θ/2) − e₁e₂·sin(θ/2). Composing turns multiplies rotors and adds angles.
- **E(n)**, for steps, readings and projections. Ordinary n-dimensional space with every square 1. States and readers are vectors and a reading is their scalar product. A linear step is given by the images of the basis vectors; the coefficient of the outer product of those images on the unit volume is its determinant, and `grade_trace` is the trace of its action on blades of one grade.

Some cards use other algebras and say so: LOCAL.AFFINE uses a line with a point at infinity, with squares 1, 1 and −1; HARM.SALEM uses squares 1, 1, 1 and −1; HARM.REFLECT builds a hyperbolic star in its own form, with seven squares 1 and one −1; HARM.NULL checks an expanding trivector in three orthogonal planes of signature (1,1).

Geometric algebra classifies maps; it adds no information. Agreement of two routes becomes an equation between multivectors. A determinant requires a linear map from a space to itself. For rounding (nonlinear) or a read to fewer coordinates (rectangular), compare **fibers** instead: which inputs share an output? [CORE.PROMISE](https://github.com/infimalabs/morph/blob/HEAD/docs/atlas/core.md#corepromise--four-kinds-of-promise-and-the-rule-for-keeping-a-mechanism) contrasts these with a singular projector. Golden and plastic are reference marks, not settings.

## Kinds of arrow

- **ratio**: multiplies a positive quantity. Ratios compose by adding logs, in any order (CORE.SCALE).
- **turn**: moves a position around a circle. Turns in one plane compose by adding angles, in any order; turns in different planes do not commute in general (FRAME.TURN).
- **shift**: adds an amount along a line of one unit. Shifts compose by adding. A ratio and a shift do not commute, so a mixed chain is kept as an ordered word (LOCAL.AFFINE).
- **step**: moves between whole-number states with a whole-number inverse. Undo steps in reverse order.
- **reading**: assigns a number without changing the state. Pull the reader back through an invertible chain in reverse order to read the same number at the start (BRIDGE.PAIR). Compare readings only at one epoch, unit and alignment.
- **projection**: merges inputs by rounding, flooring, dropping coordinates or applying a singular linear projector. Only questions constant on each fiber survive (SENSE.FIBER). Carrying the missing remainder can restore invertibility (CORE.CREDIT.GRANT).

Read an arrow as `kind; effect; marks`. A `+` combines kinds or effects. The **Information** field says which inputs or questions each effect concerns:

- **keeps**: the output determines the input.
- **forgets**: distinct inputs can give the same output.
- **buys**: a priced observation narrows the possibilities.
- **carries**: the next operation receives state from this one.

For example, DIAL.PATH is `projection; carries + forgets`. Each tick passes the moving state to the next. At a fixed final charge, starts in the same basin approach the same rest. Knowing that rest does not recover the route.

Marks are optional. **multi-scale** means the same rule applies at each level of a nesting or ladder (CORE.SCALE). **aligns** means the readings are brought into a common frame before comparison (SENSE.ALIGN).

## Proof pages

Follow **Evidence** to the full argument (`.M` for the ordinary calculation,
`.G` for geometric algebra). One proof page can serve different decisions:
the [core recipes](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/recipes.md) distinguish recovering an
address from correcting a grant after its cost changes.

## How a claim is judged

[CORE.PROMISE](https://github.com/infimalabs/morph/blob/HEAD/docs/atlas/core.md#corepromise--four-kinds-of-promise-and-the-rule-for-keeping-a-mechanism)
asks what must survive the step. An exact obstruction needs one admissible
counterexample; a finite loss needs named cases, prices and rivals. Equal
maps give a tie, not evidence of extra information. Changing the comparator
can change the winner; an untested use has no measured rate.

Set the service floor and acceptable cost gap before comparing. Give rivals
the same information, choices, deadline and prices. Charge for reads and
switches; show missed obligations and the worst eligible gap per regime.
A pooled tie can hide a loss on one record ([HOST.HOLDOUT](https://github.com/infimalabs/morph/blob/HEAD/docs/atlas/host.md#hostholdout--a-choice-must-survive-records-it-was-not-made-on)).
See [what changes the decision](https://github.com/infimalabs/morph/blob/HEAD/docs/feedback.md#what-changes-the-decision)
for the fixed rule, added reading and stored history comparisons.

Judge live advice on what was known when it was due. Hindsight can bound
the best cost but cannot serve as a live rival. `evidence::decide` and
`pump::entry` give advice, not permission to read, buy or act.

### Four exact controls

`cargo run --locked --offline --features experimental --example control_cases` puts a correct call and a deliberately incomplete one on the same enumerated cases, at least 100 distinct inputs per arm. One counterexample refutes an all-input claim; the counts are not rates.

| Question | Correct call | Incomplete control |
|---|---|---|
| Recover the addressed unit, not just its cell: 750 `(three widths, rank)` cases, widths 0…4 | `Partition::locate` and `rank`: 750/750 | keep the cell, assume offset zero: 300/750 |
| Second grant across a checkpoint: 289 ordered pairs of sixteenth-shares | keep the `Credit` carry: 289/289 | reset at the checkpoint: 225/289; both still conserve the offer |
| Integer widths for weights `[a,1]` with budget `a+1`, 256 even `a` per range | from `a=2`: 256/256 exact | from `a=2^53`: 0/256 exact yet 256/256 conserve the budget, because the sum rounds before normalizing |
| Undo one step of a parked triple and recover all five integers, 512 triples | the parked words: 512/512 | assume zero discrepancies: 512/512 on embedded histories, 0/512 after adding one to the oldest word |

## Where two and three enter

The [study of 2 and 3 in plastic’s law](https://github.com/infimalabs/morph/blob/HEAD/docs/math/plastic/two-and-three.md) compares the cubics of discriminants −23, −31 and −59. Which results follow from the degree, and which change with the charge?

## Means

Name what the midpoint must preserve ([CORE.MEAN][mean-card]).
To replace two positive scale steps by two equal steps with the same
product, use `LogScale::compose`, then `fraction(0.5)`. To replace two
counts with equal amounts that keep the total, use their arithmetic mean.
To pool shares from different totals, add the counts and add the totals.

## Worked compositions

The full run executes `examples/atlas/gallery.rs`: five chains checked
in plain coordinates and through the algebra.

1. **A changed address, the same unit** (CORE.WEIGHTS, CORE.PARTITION, LOCAL.REFINE).
   Ends 3, 5, 6 put byte 4 at `(1,1)` in the fine view and `(0,4)` in
   the coarse one. The ends do not recover the weights: 3:2:1 and 3.2:1.9:0.9 tie.
2. **A paid look changes advice** (SENSE.FIBER, HOST-COST-1).
   A reply costing 2 narrows three worlds to “do not act”; no budget
   yields abstention, and a reply from the wrong epoch is refused.
3. **A bill survives two coordinate changes** (HOST-COST-1, CORE.SCALE, BRIDGE.PAIR).
   `A` scales waits by four and `B` adds twice the moves to the new waits.
   `(7,3)` becomes `(34,3)`. Push prices by `A⁻ᵀ` then `B⁻ᵀ`, or pull
   them back by `Bᵀ` then `Aᵀ`: both bills are 304. Wrong order gives 232
   or 376; `(33,3)` has no whole-number preimage.
4. **A rest need not admit a first step** (DIAL.ENTRY, DIAL.PATH, DIAL.CHART, CORE.CUBIC).
   Three votes in `{−1,0,+1}` supply charges −3 through +3. From 1,
   −3 settles near 0.3222 and +3 refuses at the pole; from 1.618,
   +3 reaches its static rest near 1.8794. At charge 2, starting
   from 0.5 is unsafe. None of this validates votes as a policy:
   a clipped tally also loses the size of a later reversal
   (`docs/math/readouts.md`), and the fixed dial policy lost its
   promotion comparison (`docs/proofs/mode.md`).
5. **A pair can refuse to compose** (CORE.PARTITION, BRIDGE.TAGS, SENSE.FIBER).
   Unit 5 in six units has no address in four; `bridge::separate` refuses
   mismatched units, and a reading from one epoch is refused in another.

[partition-card]: core.md#corepartition--the-exact-address-of-a-unit
[mean-card]: core.md#coremean--what-a-midpoint-preserves
[core]: core.md
[local]: local.md
[host]: host.md
[sense]: sense.md
[frame]: frame.md
[dial]: dial.md
[harm]: harm.md
[toolbox]: https://github.com/infimalabs/morph/blob/HEAD/docs/atlas/toolbox.md
