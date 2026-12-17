# When the comparator moves between digits

## What survives a wrong-looking bit?

One normalized sample $x$ is held while the converter emits digits. In base two there is one threshold at half scale: moving it can commit a leading bit that no later digit can correct. At base $1<b<2$, there is an **overlap**: two choices for the next bit can both lead to the same reconstructed input, using different later bits. The comparator can move *on every decision* inside that overlap without breaking the nominal error bound. No estimator has to detect the movement.

In register coordinates the nominal update shifts the stored values and appends the weighted sum of feedback taps minus digit $d$. Let $w$ be the left eigenvector for the positive base $b$, normalized to one on the newest register. The measured coordinate $y=w\cdot u$ obeys $y'=by-d$. Digits range from 0 to $M$; the full projected span is $S=M/(b-1)$. Acquisition puts $Sx/w_0$ in the oldest register and zero in the others. After $N$ digits the external decoder uses their fixed weights $b^{-j}/S$, starting at $j=1$, and adds the nominal midpoint tail $b^{-N}/2$. The missing part of $x$ is bounded by that midpoint error whenever $0\le y_N\le S$.

For binary digits, both choices leave $y'$ in range when $y/S$ lies between $(b-1)/b$ and $1/b$. At plastic these ends are $\rho^{-5}$ and $\rho^{-1}$: **one comparator can wander between two places**, not two independently moving boundaries as in the [moving rim](../recursive/ring/refinements.md#move-the-cuts-while-a-mark-is-traveling). The cubic law $\rho^3=\rho+1$ realizes the base with feedback taps at lags 2 and 3. The other law $\rho^5=\rho^4+1$ realizes it with lags 1 and 5. Neither needs an irrational feedback gain, but both still need a weighted comparator and references. The redundant gain-two control instead emits one of three digits using two parallel comparators.

**Information flow.** The comparator observes one scalar projection and sends only a digit. An error along the expanding value direction can alter the digits and hence the decoded sample. A disturbance in the kernel of $w$ is initially invisible to that comparator. In the nominal plastic three-register update the two remaining modes form a real plane: the conjugate eigenvalues have magnitude 0.868837 and angles ±139.67°. In modal coordinates a displacement in that plane turns and shrinks.

The [line, radius and area identity](../identities/stations.md#how-the-other-two-solutions-move-a-point) applies to the nominal linear update. It does not bound errors in the digit decision.

[Daubechies, Güntürk, Wang and Yılmaz, *The Golden Ratio Encoder*, §III](https://arxiv.org/abs/0809.1257) give the update $(u,v)\mapsto(v,u+v-d)$ with a comparator on $u+\alpha v$. Here $y=u/\phi+v$ gives their $\alpha=\phi$ observation up to scaling. The normalized full-scale initialization and midpoint decoder here follow the projected bound above. The paper's robustness result is not a theorem about drifting feedback taps, DACs, arbitrary noisy transfers or the plastic recurrences.

## Does the same-base multiplier ever lose on a harder tape?

The same-base multiplier obeys the same projected digit law in exact arithmetic. A change to the threshold inside the overlap is covered by that identity; errors in the gain or in digit subtraction change the law itself. No ranking under those faults follows from overlap width.
