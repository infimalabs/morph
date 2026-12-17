# Can a quantum processor test a dark junction?

**Protocol, not a device result.** A gate processor can emulate the eight-site
single-excitation Hamiltonian and test whether a fixed hub measurement is blind
while a reference remains entangled with the recovered logical qubit. This
is not a qualification of a native analog junction or its environment. The
[fixed binary port identity](../../math/readouts.md#how-much-can-one-binary-port-distinguish)
and its integer certificate apply to either implementation.

## Operators and ideal controls

Number the sites from the short tip to the long tip, $j=0,\ldots,7$: the hub
is $h=2$ and the long tip is $u=7$. Set $\hbar=1$ and $J>0$. The storage
operator and fixed binary event are

$$
H_\delta=J\sum_{j=0}^{6} (|j\rangle\langle j+1|+|j+1\rangle\langle j|)
         +\delta |u\rangle\langle u|,\qquad M_h=|h\rangle\langle h|.
$$

For $\delta=0$, order the entries by site. The $+J$ state is
$v_+=(1,1,0,-1,-1,0,1,1)/\sqrt6$. Multiplying entry $j$ by $(-1)^j$
gives $v_-$ at $-J$: this diagonal sign operator anticommutes with $H_0$.
Both vectors vanish at the hub; every superposition evolves inside the
code with $V^\dagger e^{-iH_0\tau}V=e^{-iJ\tau Z}$, where $V$ has columns
$v_+,v_-$. More generally, dividing two arms of lengths $a,b$ at the hub
leaves exactly $\gcd(a+1,b+1)-1$ invisible modes: the sine eigenvector with
index $k$ on the uncut path vanishes at the hub iff $(a+b+2)$ divides
$k(a+1)$. This is the path-eigenbasis instance of [adjacency
observability](https://arxiv.org/abs/1010.3231), not a new controllability law.

The unperturbed arms share only the energies $\pm J$. The dimensionless long-arm
characteristic polynomial changes from $p_5$ to $p_5-(\delta/J)p_4$ under
tip detuning, where $p_0=1$, $p_1=x$ and $p_{n+1}=xp_n-p_{n-1}$.
Since $p_4(\pm1)=-1$, the two energies no longer match for $\delta\ne0$.
For either original basis input, the first changed hub amplitude in
$e^{-iH_\delta\tau}$ is $-\delta J^5 v_\pm(u)\tau^6/6!$: one action of
the tip detuning followed by the five edges to the hub. This is an ideal
short-time coefficient, not a detectable onset or a fit target. If the
initial tip amplitude of a particular superposition cancels, its leading
term is later. Choose finite dwell times from the full operator before
unblinding; show that the chosen detuning control is above the planned
measurement floor.

## Can we move the state while the hub stays dark?

**Start in $v_+$ and end in $v_-$, up to phase, by time $T$.** Pause the
hopping. Advance the phase of sites 1, 3, 7 by a quarter turn and delay
0, 4, 6 by as much, at constant speed. Leave the nodes 2 and 5 alone.
Halfway the two modes have equal weight. At the end the two groups
have opposite signs relative to their start, up to a common phase. Even watching every
site probability would show no change. Decode in the $v_+,v_-$ basis to
tell whether the swap worked.

Indeed the alternating sign $S_{jj}=(-1)^j$ exchanges the columns of $V$.
On the code it acts as $X$, while $H_0/J$ acts as $Z$. For
$\theta=\pi t/(2T)$ the path is

$$\psi(t)=V e^{-i\theta X}\binom{1}{0}=\cos\theta\,v_+-i\sin\theta\,v_-.$$

Waiting with hopping on instead gives opposite phases to the modes.
Together these are rotations about two axes; no knowledge of the input
is needed to apply the gate. A hub phase alone acts as identity. A sign
flip on tip 7 alone also starts with zero hub amplitude but leaves the
code: after hopping resumes the changed amplitude reaches the hub at
order five, along the unique shortest path.

**What is minimized?** Allow switchable uniform hopping and real site
drives $d_j(t)$ that preserve the whole code throughout. Price only
$C=\int_0^T\sum_j d_j^2\,dt$, not device energy or switching. The drives
must agree on each occupied parity class: $v_+\pm v_-$ have disjoint
supports, with just one code direction on each. Write the two values
as $c+u,c-u$. The logical Hamiltonian is $J(t)Z+cI+uX$. For population
$p$ in the second mode, its off-diagonal term gives
$|\dot p|\le 2|u|\sqrt{p(1-p)}$. Thus moving $\arcsin\sqrt p$ from
zero to $\pi/2$ costs

$$C\ge 6\int_0^T u^2\,dt\ge \frac6T\left(\int_0^T |u|\,dt\right)^2
\ge \frac{3\pi^2}{2T}.$$

The path above attains this with $c=0$ and $u=\pi/(2T)$. Turning just
sites 1, 3, 7 by a half turn gives the same final ray at twice the cost.

**Undo a wait.** With ideal sign gates and the same undetuned hopping,
$SH_0S=-H_0$, so for $U(t)=e^{-iH_0t}$,
$S U(t_2) S U(t_1)=U(t_1-t_2)$. Equal waits cancel without knowing $J$;
unequal waits can change the relative phase while the hub stays dark.
This identity on the entire path uses the full $S$, including site 5.
In the compact encoding below it is a Z on each address bit: adjacent
[Gray addresses](../../math/representations.md#what-does-the-same-word-read-on-ordinary-octonions)
alternate parity. In one-hot it is a sign on every odd site. These are
ideal gate actions, not a guarantee about intermediate compiled gates.
This echo is a separate control, not the recovery used in the test below.

[Replay](../../../src/experimental/star.rs):
`cargo test --locked --offline --features experimental --lib dark_path_control`.

## Two gate-model encodings of the same operator

- **Compact:** use three data qubits for the site addresses `000, 001, 011,
  010, 110, 111, 101, 100` in order. Every neighboring pair differs in one
  bit. An edge exponential for dwell $\Delta$ is $R_x(2J\Delta)$ on that
  bit controlled on the other two bits of the pair. The detuning is a
  phase $e^{-i\delta\Delta}$ only on address `100`. The binary read is
  equality to `011`, not the read of a single address bit. Three data
  qubits are necessary for an isometric encoding of all eight basis
  states on qubits; this does not minimize compiled gates.
- **One-hot:** use eight data qubits with one excitation. The edge operator
  on the full register is $J(X_jX_{j+1}+Y_jY_{j+1})/2$, so its exponential
  exchanges only the `01`/`10` amplitudes; tip detuning is the phase
  $\exp[-i\delta\Delta(I-Z_7)/2]$ and the hub event is $(I-Z_2)/2$.
  A junction measurement must count preparation or evolution outside the
  one-excitation sector as error, not discard it from the trial tally.

Both encodings need one further qubit for the bypass reference. Exact compact
$8\times8$ synthesis can be a cross-check. For a gate sequence with an explicit
tip intervention, split the edge sums into disjoint even and odd edges $A,B$
(four and three edges) and let $D=\delta |u\rangle\langle u|$. One symmetric
step is $e^{-iD\Delta/2}e^{-iA\Delta/2}e^{-iB\Delta}e^{-iA\Delta/2}e^{-iD\Delta/2}$:
eleven two-level rotations and two half tip phases, before merging adjacent
steps or routing. Finite product formulas need not leave the ideal dark
plane invariant. Check the compiled ideal operator at the chosen dwell times
with two step sizes against exact matrix evolution, including the bright
control. Freeze the physical mapping and compile preparation, storage and
recovery as separate blocks. Do not let whole-circuit synthesis replace the
storage block with its action only on the known test inputs. Store actual
compiled gates/depth and calibrations, not just the nominal qubit count.

## What to measure on a reserved device

1. **A fixed port.** Randomize the six eigenstates of logical $X,Y,Z$. At
   each planned dwell time, make a fresh trial and measure the hub event
   before decoding. Keep click and non-click counts; an invalid read is not
   proof of no click. Freeze the site and threshold throughout. Convert
   simultaneous, calibration-aware probability intervals to outward-rounded
   integer endpoints on a common denominator. Compare the upper bound from
   `experimental::binary_port::certify` to a predeclared contrast margin.
   Also bound the absolute event probability if testing darkness rather than
   blindness. For a time series of such endpoint measurements, each dwell
   uses a different ensemble: there is no within-trial click history.
2. **An independent coherence witness.** Prepare a Bell pair and encode one
   half with $V$; leave the reference outside the storage block. Decode
   with the same fixed isometry inverse and apply only the predeclared
   correction $e^{+iJ\tau Z}$ for the intact evolution. Do not invert the
   detuned evolution or refit phase after seeing test results. Randomize
   trusted $XX$ and $ZZ$ measurement settings after any preparation herald.
   Use a fixed basis-independent code membership flag (after decoding, the
   auxiliary code bits are zero). Give flagged erasures score zero, not a
   fixed click value or a dropped trial. Count all announced trials and
   separately bound readout errors, including basis-dependent misses. For a
   separable state, Cauchy–Schwarz on the two local Bloch coordinates gives
   $|\langle XX\rangle|+|\langle ZZ\rangle|\le 1$; extending each logical
   observable by zero on an independently characterized erasure sector
   preserves the bound. Use a simultaneous lower confidence bound on
   $\langle XX\rangle+\langle ZZ\rangle$ for the prepared Bell signs. The
   ideal bypass gives 2, and an equal mixture after logical dephasing gives
   1. This is a trusted-device witness, not a Bell test.
3. **Controls and stop rule.** Interleave intact, same-duration sham and
   one-tip-detuned trials on the same mapping. Use a direct hub preparation
   as a bright readout control, an encode/decode bypass to price preparation
   and recovery, and logical dephasing before storage to remove phase
   without changing the logical populations. Freeze shot budgets and
   acceptance margins on calibration runs. An unqualified device, a failed
   control, a contrast bound above the equivalence margin, and a measured
   contrast with a positive lower bound are different outcomes. Publish
   raw counts by circuit and setting, calibration, circuit depth, separately
   reported erasures, and confidence bounds. Do not use simulator data in
   place of device counts.

The four-qubit compact route uses destructive endpoint snapshots on fresh
runs. If the question requires monitoring **during the same storage trial**,
add a reusable meter ancilla and use a fixed, calibrated controlled flag for
the hub event at named times before recovery. Keep that same monitor schedule
on coherence trials. This changes the channel, including possible measurement
backaction; the unmonitored Taylor coefficient is not a prediction of its
click history. A native junction would instead require independently
calibrated physical hopping and tip detuning, a physical hub coupling and
reference recovery. The gate model tests the compiled encoding and specified
observable, not the absence of leakage into other meters or the environment.
