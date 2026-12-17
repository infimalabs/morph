# Which probe should a six-number reader buy?

These models and replays are not measurements of a physical instrument.

## Recover six coefficients through one restricted instrument

Write the entry state as $x=A+\phi B$. Each of $A,B$ is a triple of integer coefficients on $(1,\rho,\rho^2)$. The plastic trace keeps those three coordinates and sums the two golden conjugate readings. It gives $u=2A+B$. Multiplying by golden sends $(A,B)$ to $(B,A+B)$ because $\phi^2=\phi+1$. The second reading gives $v=A+3B$. Component by component,

$$A=(3u-v)/5,\qquad B=(2v-u)/5.$$

For $(3,1,4\mid1,5,9)$ the readings are $(7,7,17)$ and $(6,16,31)$. A second plastic read at rest or after plastic motion still leaves rank three; simultaneous golden and plastic reads give rank four. One golden move between plastic reads gives rank six. If the host already supplies six coefficients, read them directly. The [weak-signal control](recursive/six/parts.md#can-a-paid-change-of-view-extract-a-weak-signal) uses that gain to recover a sign.

**Which substitutes work?** Let the coefficients now range over the field $F=\mathbb{Q}(\rho)$. For a known multiplier $h=c+d\phi$ with $c,d\in F$, the second reading is $(2c+d)A+(c+3d)B$. The two equations have determinant $5d$. A nonzero golden component is exactly what makes the two reads sufficient over $F$. This gives a compatibility test for alternative probes. Exact integer decoding, representable range, noise and motion cost place further conditions on using one. The forward golden probe has $c=0,d=1$.

**A plausible wrong entry.** Pair the first trace above with $(11,16,31)$ from another sample, $(8,1,4\mid1,5,9)$. Exact division returns $(2,1,4\mid3,5,9)$, neither input. Require distinct acquisition IDs, the same declared source, held entry version and calibrated reader, and the requested move on the second receipt. Re-expressing an old receipt keeps its ID. Matching tags do not prove a physical source stood still or the errors were independent.

### Forward or inverse when the readings have errors?

A physical inverse golden step has $h=\phi^{-1}=\phi-1$. Its second reading is $w=-A+2B$. The two rows $(2,1)$ and $(-1,2)$ are orthogonal and have equal length. Exact recovery gives $A=(2u-w)/5$ and $B=(u+2w)/5$. For the example above the inverse reading is $(-1,9,14)$.

For acquired raw errors with mean zero, equal variance $\sigma^2$ and correlation $r$, the sum of the two decoded variances is $\sigma^2(3-2r)/5$ forward and $2\sigma^2/5$ inverse. At independence the inverse saves a third; if $r>1/2$, forward wins. Computing $w=v-u$ from the forward pair just changes coordinates on the same errors. This prices neither motion nor gain changes. Exact divisibility and continuous variance are separate tests.

### Through a port that returns only one integer

Read the unnormalized total trace before **each** move on this loop:

$$\times\rho,\quad\times\rho,\quad\times\phi,\quad\div\rho,\quad\div\rho,\quad\div\phi.$$

The visited multipliers are $1,\rho,\rho^2,\phi\rho^2,\phi\rho,\phi$. They are the six field-basis elements in a different order. The first three readings recover the first plastic triple. The last three, taken in reverse order, recover the post-golden triple. The two-read formula then recovers the register. In the worked example the six scalars are **55, 65, 69, 122, 125, 80**. The sixth move returns the state to its entry value.

For unrestricted integer registers, fewer than six rational-linear readings leave a nonzero integer difference invisible. A closed walk of fewer than six moves visits fewer than six different reading positions. So six moves are minimal **under this port and movement contract**. The fixed product clock also has full rational rank, but modulo seven it misses a change the loop sees on its second read. [Trace pairing, motion costs and checked replay](../proofs/unity.md#which-six-moves-expose-the-missing-residue).

## Choose by the observation

Use the [six-coefficient walk](recursive/six/walk.md) for the canonical plastic–golden–plastic read, the scalar loop for an interface that really returns only one linear scalar, and the [paid acquisition comparison](../proofs/acquisition.md) before paying for a live receipt. A [change of metric](../proofs/bridge.md#what-should-a-metric-cutover-retain) instead calls for the new reader on the old state. Find other mechanisms by [the decision they support](../atlas/toolbox.md).
