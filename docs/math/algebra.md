# Algebra of the recurrence operators

A scale multiplies a number; a shift acts on a whole history: $(Es)_t=s_{t+1}$. If $P(E)s=0$, two filters that differ by a multiple of $P$ give identical readings on **every** such history. This is the test for replacing an arithmetic operation by a time shift. It says nothing about generic integer weights.

| What the calculation needs | What that assumption buys |
|---|---|
| Any specified linear law | Polynomial filtering, stride traces, erasure equations; none requires an irrational split. |
| Determinant $\pm1$ on integer states | Integral undo at **every** input, not just at compatible readings. |
| The particular golden and plastic polynomials | The sum and difference of adjacent values are exact shifted readings, with the [delays derived from their laws](recurrences/steps.md#when-addition-or-subtraction-is-a-shift). |
| Coprime field degrees, then multiplicative independence | The shared field elements are rational, so [no nontrivial powers coincide](scale.md#why-the-powers-meet-only-at-one). |

The unit of account matters here. No product $x=\phi^a\rho^b$ other than $1$ is rational, so for any integer $N>0$, $Nx$ is neither an integer nor a half-integer. This distinguishes the *ideal* boundary, not necessarily its recorded address: at $N=1$ both $1/\phi$ and the rational $3/5$ round to one. Keeping two exponent counts preserves the exact scale; keeping just the rounded address does not. Neither observation tests a change of curvature.

## Advance a clock

Start with the [step, stride and switch rules](recurrences/steps.md). Sampling every other tick is not the same as changing the law every tick.

- <a name="when-addition-or-subtraction-is-a-shift"></a>[When is addition or subtraction a shift?](recurrences/steps.md#when-addition-or-subtraction-is-a-shift)
- [A moving face and bulk from one history](recurrences/steps.md#a-moving-face-and-bulk-from-one-history)
- <a name="one-step-its-reverse-and-its-stride"></a>[One step, its reverse and its stride](recurrences/steps.md#one-step-its-reverse-and-its-stride)
- <a name="chain-two-laws-on-one-clock"></a>[Chain two laws on one clock](recurrences/steps.md#chain-two-laws-on-one-clock)
- <a name="read-through-the-fold-on-the-original-clock"></a>[Read through the fold on the original clock](recurrences/steps.md#read-through-the-fold-on-the-original-clock)
- <a name="reversible-clock-filters"></a>[Which clock filters are reversible?](recurrences/steps.md#reversible-clock-filters)

## Separate, repair or total a history

If you observe a **sum**, start with [separation](recurrences/separation.md). If the words are missing or suspect, start with [repair](recurrences/repair.md). Repairing the sum does not recover [source labels](recurrences/labels.md).

- <a name="when-one-law-can-read-through-another"></a>[When one law can read through another](recurrences/separation.md#when-one-law-can-read-through-another)
- <a name="add-a-six-beat-rotation"></a>[Add a six-beat rotation](recurrences/separation.md#add-a-six-beat-rotation)
- [Did the observed motion come from the lower or higher rung?](recurrences/separation.md#did-the-observed-motion-come-from-the-lower-or-higher-delay)
- [Does an unused word favour the neighbouring rung?](recurrences/separation.md#does-an-unused-word-favour-the-neighbouring-rung)
- <a name="separate-four-added-histories"></a>[Separate four added histories](recurrences/separation.md#separate-four-added-histories)
- [Separate the sixth turn from a Coxeter rung](recurrences/separation.md#separate-the-sixth-turn-from-a-coxeter-rung)
- <a name="split-integer-tones-below-their-common-period"></a>[Split integer tones below their common period](recurrences/separation.md#split-integer-tones-below-their-common-period)
- [What a permanent register remembers about repeated splits](recurrences/register.md)
- [What order is visible inside one five-slot clock?](recurrences/separation.md#what-order-is-visible-inside-one-five-slot-clock)
- <a name="bound-the-split-and-count-its-repairs"></a>[Bound the split and count its repairs](recurrences/repair.md#bound-the-split-and-count-its-repairs)
- <a name="removing-drift-restoring-a-word-pricing-error"></a>[Remove drift without losing the component of interest](recurrences/repair.md#removing-drift-restoring-a-word-pricing-error)
- <a name="restore-one-reading"></a>[Restore one reading](recurrences/repair.md#restore-one-reading)
- [Correct a raw count across lost transmissions](recurrences/gaps.md#correct-a-raw-count-across-lost-transmissions)
- <a name="account-for-offset-and-noise"></a>[Account for offset and noise](recurrences/repair.md#account-for-offset-and-noise)
- <a name="read-one-charge-from-five-added-histories"></a>[Read one charge from five added histories](recurrences/labels.md#read-one-charge-from-five-added-histories)
- <a name="recover-labels-with-two-fixed-taps"></a>[Recover labels with fixed or switched taps](recurrences/labels.md#recover-labels-with-two-fixed-taps)
- [Which labelled slots are visible in three totals?](recurrences/totals.md#which-labelled-slots-are-visible-in-three-totals)
- <a name="sum-a-history-from-two-boundary-states"></a>[Sum a history from two boundary states](recurrences/totals.md#sum-a-history-from-two-boundary-states)

## Compare states or readers

The [clock rulers](recurrences/rulers.md) distinguish a law that preserves a length from a ruler that changes with the state. A second *observed* clock buys information that a computed copy does not.

- <a name="which-clock-steps-are-versors"></a>[Which clock steps are versors?](recurrences/rulers.md#which-clock-steps-are-versors)
- <a name="the-hankel-volume"></a>[The Hankel volume](recurrences/rulers.md#the-hankel-volume)
- <a name="the-doubled-state-and-reader"></a>[The doubled state and reader](recurrences/rulers.md#the-doubled-state-and-reader)
- <a name="a-positive-ruler-for-a-scheduled-drive"></a>[A positive ruler for a scheduled drive](recurrences/rulers.md#a-positive-ruler-for-a-scheduled-drive)
- <a name="a-ruler-read-from-the-current-state"></a>[A ruler read from the current state](recurrences/rulers.md#a-ruler-read-from-the-current-state)
- <a name="when-one-clock-reads-another"></a>[When one clock reads another](recurrences/rulers.md#when-one-clock-reads-another)

## Read a plastic state, volume or counter

The [growth and spiral modes](plastic/modes.md) describe one state. Counting [integer volume classes](plastic/volumes.md) and interpreting [wrapped observations](plastic/counters.md) ask different questions of the same law.

- <a name="the-step-as-a-screw-about-the-growth-pole"></a>[The step as a screw about the growth pole](plastic/modes.md#the-step-as-a-screw-about-the-growth-pole)
- <a name="growth-and-spiral-in-plastic-number-coordinates"></a>[Growth and spiral in plastic-number coordinates](plastic/modes.md#growth-and-spiral-in-plastic-number-coordinates)
- <a name="which-volumes-occur"></a>[Which volumes occur?](plastic/volumes.md#which-volumes-occur)
- <a name="reading-gain-and-lag-on-a-wrapping-clock"></a>[What relative gain and lag fit these snapshots?](plastic/counters.md#reading-gain-and-lag-on-a-wrapping-clock)
- <a name="two-readings-tell-whether-the-split-needs-fractions"></a>[Does the split need fractions?](plastic/counters.md#two-readings-tell-whether-the-split-needs-fractions)
- [Which factor did the counts see modulo 23?](plastic/counters.md#which-factor-did-the-counts-see)
- <a name="how-long-a-wrapping-counter-takes-to-repeat"></a>[When does this wrapping counter repeat?](plastic/counters.md#how-long-a-wrapping-counter-takes-to-repeat)
