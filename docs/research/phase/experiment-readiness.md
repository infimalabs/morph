# What would distinguish a physical result from a replay?

**None of these comparisons has a calibrated device record here.** A replay predicts which reading should change. It cannot establish that the instrument resolves the change.

Before unblinding, fix the intervention, meter, usable range, controls and decision margins. Use independent calibration to budget uncertainty, trial count and instrument time. Record the device, operator, settings, timestamps and every attempted trial, including missing or invalid readings and their causes.

* **Not run:** no authorized acquisition with attributable records. A missing measurement is not a null.
* **Invalid comparison:** a sham or positive control fails.
* **With valid controls:** the entire uncertainty interval must lie inside the acceptance region to pass. An interval wholly outside rejects the prediction; one spanning the boundary is inconclusive. Failure to resolve a difference does not establish equivalence.

## Which reading breaks the tie?

| Comparison | Decisive control |
|---|---|
| [Feedback or replay](../../math/plastic/modes.md) | From +1, delay the first completion contact one tick without changing the packet. An independent launch monitor should read short at 6 for feedback, long at 6 for a fixed long branch, long at 5 for replay. Cut the contact to test suppression. Calibrate arrival and launch timing separately. |
| [Split RF shunt](../../math/readouts.md#what-does-a-shunt-split-preserve) | Compare all four switch settings and an unchanged reseated stub at calibrated reference planes. The shortest branches preserve scattering at the reference frequency but lower the local susceptance slope. An extra half wave can hide even that difference; measure branch lengths independently. |
| [Marked loop](../../math/readouts.md#can-one-center-detect-frustration-around-a-loop) | Match the first backtrack. At tick three the declared stretch, turn and cut return $3v,-v,0$ for the same nonzero launch $v$. A turn and its inverse tie until a known turn marks one edge. In the [optical comparison](../../math/readouts.md#can-three-polarizers-hide-the-orientation-of-a-loop), a reference field of $i$ separates the two orientations; a field of $1$ does not. |
| [Thermal contact](../recursive/conditioning.md#would-another-physical-interface-be-visible) | Test a calibrated contact against a homogeneous sham. To locate it, match steady resistance across layouts and use a transient statistic whose predicted intervals separate. Conserved power alone cannot even count contacts. |
| [Finite diffraction](../../proofs/frame/patterns.md#which-fourier-probes-distinguish-golden-and-plastic-point-sets) | Survey positions and weights independently. Compare blind matched, crossed and shuffled specimens at two apertures, including a nearby off-module frequency. Measure both quadratures for phase. Keep every candidate consistent with the error bounds; brightness cannot certify exact membership. |

**Sign needs its own control.** A stiffness reading unchanged by reversing preload cannot identify its sign. Compare opposite displacements with a linear spring control and bound friction and slack. The [symmetric spring model](switching-notch.md#can-two-active-partners-sound-like-one-on-the-port-clock) also loses the partner label at the center. A two-tank electrical switch would test a different contrast: reverse the prepared sign on each arm and compare both branch voltages and the fixed pickup against an energized dummy switch and a common-mode input. Bound loading, switching charge, loss and timing jitter independently.

**Range is a separate measurement.** For the [curved cut](../recursive/conditioning.md#a-split-that-survives-its-own-recursion), two points on one bearing can lie in different children. Keep both labels possible unless the calibrated bearing and range bounds lie wholly in one child. Compare with two ranges that stay in one child. This is a geometric criterion, not a specimen reading.

## Which trials count?

* **[Two-qubit pulse](../../math/plastic/modes.md#which-pulse-histories-agree-even-when-the-weight-is-detuned).** Keep all six entries per tape, including repeats. Interleave reset and coherent runs. For reset, test identity, equivalence at the matched weight and both signed contrasts: parity gives $-1/3$, detuning to $1/2$ gives $25/1536$. Resolving the larger contrast does not resolve the smaller.
* **[Thresholded pairs](switching-notch.md#does-a-threshold-improve-the-source-or-just-select-different-trials).** For each of four setting pairs, keep every announced trial and score no-clicks as zero. Compare with the unthresholded source. Coincidences alone cannot supply the all-trial denominators.
* **[Dark junction](dark-junction.md#what-to-measure-on-a-reserved-device).** Bound both hub probability and its contrast; require a reference score above the separable bound with erasures counted. Use bright, detuned, bypass and dephased controls. Check a compiled circuit at two step sizes. Fresh endpoint trials establish neither a monitored history nor the behavior of a native eight-site device. The latter needs independent calibration of the couplings, hub pickup, background and intervention leakage.

**Code overlap alone need not mean transfer.** Append three empty sites to the long arm of the [ideal eight-site path](dark-junction.md#operators-and-ideal-controls). The new $+J$ mode continues the old pattern with $0,-1,-1$ before normalization. The $-J$ mode alternates the signs. In either case the old mode already matches six of eight nonzero entries, so the squared overlap is $6/8$ before anything moves. After the fixed-size controls pass, compare a calibrated ramp with a sudden switch, no change and destructive transfer. Require occupation on the added sites, preservation of the reference and a gain over the sudden switch with the same final decoder.
