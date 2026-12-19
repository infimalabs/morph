# An unattended governor with a hard limit

```sh
cargo run --offline --release --example governor
```

A simulated pool has 128 slots and three branches. The [governor](../../../examples/governor.rs) chooses how many slots to activate and how to divide them. At 64 active slots it grants `[32,16,16]`; at 128 it grants `[111,14,3]`. Increasing total activity need not grow every branch.

## What the dial remembers

The dial address is an integer $k\in[-32,16]$, initially zero. The requested level is $L=64\exp(k\log(2)/16)$; its nearest whole number $N$ is the active total. Put $r=L/64$. The demo gives the three branches weights $(2r^2,1,r^{-2})$, declaring their different sensitivities in advance. `LogScale::compose` forms the squared rate, `inverse` the reciprocal, and `Weights::ends(N)` freezes the normalized cuts. Widths are endpoint differences. These branches respond differently to **one** signal; this does not let them make three independent requests.

**Conservation.** For ends $0=E_0\le E_1\le E_2\le E_3=N$ and spare capacity $128-N$, the sum is $(128-N)+\sum_i(E_i-E_{i-1})=128$. The code checks this on every tick in every arm. Zeroing the spare capacity by always normalizing up to the cap would destroy the throttle. The real-valued sensitivity before rounding is $d\log(Np_i)/d\log N=1+s_i-\sum_jp_js_j$ when treating $N=L$ continuously; a branch may contract even for increasing $N$. At integer lock-in the branch moves in whole slots.

**Reversibility.** Issued adjacent moves add $+1$ or $-1$ to the address; their inverse returns the same integer, hence the same evaluated branch widths. The executable checks all 48 adjacent pairs. It derives the log step from the retained address instead of accumulating floating-point drift. A refused move at an endpoint is not an issued move. This algebra does not undo past work, recover a forgotten address from rounded widths, or restore the direction latch from the current total. Mixing those meanings of “undo” would make the controller unsafe to replay.

## Which reversals still change the next grant?

**For 105 switches on one dial, 13 bits are necessary and sufficient
to issue every future capacity.** The last direction, dial and capacity
together are not enough. Try these two histories, each starting empty:

```sh
cargo run --locked --offline --example governor -- --relays 0 5 1 3 2 1
cargo run --locked --offline --example governor -- --relays 0 4 3 2 1
```

Both come down from 3 to 2 with 23 slots active. Command 1 issues **21**
versus **20**. Insert as many `3 2` loops as desired before that command:
both keep reporting 24 then 23. No fixed suffix of receipts suffices.
The first argument after `--relays` is the checkpoint; replace zero with
the printed checkpoint to continue. Only the total goes to the branch
split, not individual switch readings.

This is a separate actuator, not a change to the feedback trial. Use a
finite [Preisach](https://doi.org/10.1007/BF01349418) bank: on the integer
dial $0,\ldots,n$ give each pair $0\le i<j\le n$ one slot. Command $d$
turns it on at $d\ge j$, off at $d\le i$, otherwise leaves it alone.
Start at zero. The example adds these slots to 16; $n=14$ is the largest
grid that fits under 128. The host supplies the commands and thresholds.
With $n=2$ only $(0,2)$ can remember anything; use one ordinary latch.

**Keep a set of lengths.** In row $i$ the enabled upper thresholds are
$i+1,\ldots,p_i$. Exactly the first $d$ rows are nonempty, and their
ends $p_i$ never increase down the rows: raising the dial puts a common
floor under the ends, lowering it cuts off whole bottom rows. So their
lengths $p_i-i$ are distinct and strictly decreasing. Their sum is the
enabled count.

* Down one notch, delete the shortest length. Up one, insert the least
  missing positive length: the bottom rows ending at $d$ have lengths
  $1,\ldots,k$, all grow by one, and a new row of length one appears.
  A jump equals the intervening unit moves by the threshold rule.
* Thus an ascent of $k$ leaves the lowest $k$ bits set; a descent leaves
  them clear. Reverse by at most $k$ and return to the turning point:
  only those bits can change and the return restores them. Pop such
  loops inside out. Merely revisiting a number does not suffice: `0 2`
  and `0 4 2` end with three and seven switches on.

**The next command is the test.** Forget length one after each issue.
If it was present, the next command either deletes it first or would
have added it first. From the remaining set, list its lengths decreasing,
then 1, then the missing lengths increasing. Command $d$ takes the first
$d$ entries and issues their sum. Thus even an exact aggregate receipt
identifies the command given the previous checkpoint: prefix sums strictly
increase.

Every subset of $1,\ldots,n$ occurs. To include $n$, issue $n,1$ to keep
only $n$, then run the construction on the smaller grid with commands
increased by one. To exclude it use the smaller grid directly, starting
the induction with the empty set. Two checkpoints differing at their
largest disagreement $h\ge2$ have the same $c$ entries above $h$.
Command $c+1$ takes $h$ on one side and something smaller on the other.
That forces all $2^{n-1}$ states, even for just **one** next issue.

This counts a self-contained restart. Given the old dial $d$ for free
there are $\binom nd$ possible sets. Given also the enabled count $s$,
retain only the index among those summing to $s$. This count is exact:
at fixed $d$ distinct sets cannot differ only at length one. Even the
busiest such pair of readings leaves at least
$2^n/((n+1)(1+n(n+1)/2))$ possibilities by counting.

Replay the [literal switches and restarts](../../../examples/governor.rs)
with `cargo test --locked --offline --example governor`.

## Can I read back a lost checkpoint without emptying the pool?

**One notch above empty always suffices for a nonempty bank.** A higher
floor can defeat even adaptive probes. Start with only the current dial
$d$ and enabled count $s$ (exclude the 16 base slots). Each probe changes
the bank and reads its new total. Recover the checkpoint **and restore
the opening state**. If the past is disposable, just command $n$: every
switch is now on.

```sh
cargo run --locked --offline --example governor -- --relays 0 5 1 3 recover:1 2 1
cargo run --locked --offline --example governor -- --relays 0 4 2 3 recover:1 2 1
```

Both open at 24 slots. Probe 2 leaves 23 in either case. Probe 1
separates them, 21 versus 20. The example rebuilds both banks; the final
`2 1` checks the decisions. With `recover:2` it refuses before moving.
The floor constrains **dial**, not slots. Restoration does not undo work
issued along the way.

**Exact worst-case dip.** Write $a=d(d+1)/2$, $q=n-d$, and $B=a+dq-s$
for the deficit below the largest possible sum. If $q<2$ or $s-a<2$
the lengths are unique (at most one missing length or one unit of
excess). Otherwise the smallest downward excursion guaranteeing recovery
is

$$k=\min(d-1,\lfloor B/2\rfloor).$$

Descend one notch at a time for $k$ steps. Each drop gives the deleted
length. To see why the remaining lengths are forced, list all lengths
in decreasing order and subtract them from $n,n-1,\ldots,n-d+1$.
The deficits are nondecreasing in $[0,q]$ and sum to $B$. The last $k$
are now known. If the prefix has more than one completion it needs at
least two entries and two units, with last entry at least two (zeros
and ones alone are fixed by their sum). Thus $d-k\ge2$ and $B\ge2+2k$,
contradicting the choice of $k$. Rebuild the deleted lengths largest
first: with $c$ longer rows kept, command $c+h$ to fill through length
$h$, then $c+r$ to retain a run of $r$ lengths starting at $h$ and
descending. Neither command touches the longer rows.

**Why a detour cannot save the last notch.** For $k>0$ set $f=d-k+1$.
At floor $f$ the largest $f$ lengths can only increase componentwise.
A successful restoration cannot ever increase them. Two starts sharing
the shorter tail and the sum of the top $f$ stay indistinguishable:
any safe insertion must stay below both tops, and deletions can only
touch the common tail.

Such a pair always exists. In deficit order, reserve the last $k-1$
entries for a common tail. Start them at two and spend as much of
$B-2k$ as fits raising them to $q$, rightmost first. The remaining
prefix sum is between $2$ and $fq-2$ (since $B\le dq-2$). Pack it from
the right, up to $q$ per entry. Its extremes differ by at least two,
so moving one unit from largest to smallest and sorting gives another
prefix. Both fit: either the tail is full or the prefix sum is two.
These are reachable banks with the same opening reading, proving the
bound even when later probes depend on earlier replies.

## Does raising the dial raise service?

**A fitted line can point the wrong way.** At 64 active slots, service
70 calls for fewer slots under $70+(N-64)$ and more under $70-(N-64)$.
Neither the service error nor the last command distinguishes them.

```sh
cargo run --locked --offline --example governor -- --polarity 70:1:14 70:-1:24 70:1:22
cargo test --locked --offline --example governor polarity::
```

Give one `service-at-64:gain:ticks` per comparison window. The host
announces a new epoch, not what changed. Only the simulator sees the
stationary affine plant in each window. Use centers 64–80, gains
−1, 0 or 1 (center at least 66 for −1), and 1–240 ticks. The meter
adds one at tick 1 modulo 6, subtracts one at 4 and otherwise reports
true service. The controller knows a bound of one, not the disturbance.

For the [signed rule](../../../examples/governor/polarity.rs), put each
service band at the **rounded active total**, not the dial address.
`through_bands` checks that a line fits. At one total disjoint bands
exclude a function even if a vertical line fits. Otherwise a horizontal
line fits exactly when all bands intersect. If it does, abstain. If
not, every feasible line has the same strict slope sign: the feasible
set of slopes and intercepts is convex. This certifies a direction
under the model, not a gain magnitude or a reason for a change.
Unmarked changes of load or response can imitate either sign.

Allow one trial per epoch outside the dead zone: up a notch, or down
from the cap. An order after tick $t$ first affects service at $t+1$;
the one-tick meter delivers that reading at $t+2$. Compare the reading
that prompted the last move with the newest timely post-effect reading.
If inconclusive, wait. Otherwise feed the existing notched rule the log
error for a positive slope and its negative for a negative one. At ticks
0 and 2 of this example both plants would have given 70 at the original
setting. Instead the trial buys a reading at 67 slots: 73 or 67. The
bands separate, so at tick 3 the two commands go opposite ways.

All arms share a priced commissioning run: exact readings at addresses
`0 -1 -2 -1 0` with center 70 and gain one, drained before tick zero.
The fixed rule walks toward the best measured address. Hold stays at
zero. Neither needs later reads. Compare also the original wait-for-effect
rule and the same trial with the sign of the raw difference instead of
the band test. No arm may move more than one notch per tick. Count one
per unserved or excess unit, one per requested reading and two per
move, including trials. Useful service stops at 64 per tick. Recovery
is the first offset of a suffix of at least three ticks within three
units of goal. The last tick drains the meter without issuing orders.

On the three windows above, certification beats holding **during the
reversal** (126 versus 144), not across the tape. The raw difference
recovers in six ticks there, the certified rule in ten. Including setup,
the fixed rule costs 343, raw differences 360, holding 392, certification
450 and waiting with the wrong sign 1,140. Directional evidence alone
does not pay for delayed corrections.

Try `64:1:12` and `70:0:12`: holding avoids the read bill on the quiet
plant and the trial bill when the dial has no effect.

## Can I approve the next command without recovering the bank?

**Yes when all compatible banks agree on the service floor.** In a
four-notch fixture, dial 2 and 21 slots fit row lengths $\{1,4\}$
or $\{2,3\}$. The proposed dial 3 gives 23 and 22 slots respectively.
With a target of 22, apply without a probe, even though full readback
refuses at dial floor 2. Raise the target to 23 and the same
observation is no longer enough.

Allow dial floor 1, at least 19 slots throughout probing, and three
probe ticks. First try dial 3. The 22-slot reply allows a return to
dial 2 and a decision to hold. The 23-slot reply needs dial 1 then
2 to restore the original bank before applying the proposed dial.
The trial at dial 3 is charged work, not authorization to leave the
bank there. Tighten the probe floor to dial 2, require 21 slots
throughout, or allow only two probe ticks, and the desk abstains.

The bounded search carries each possible opening and its current bank
together. It rejects any command that violates service in any
remaining world. At every leaf the original dial and all the
corresponding bank bits must match, and the worlds must agree on
whether to apply. Price one unit per probe and one per tick waiting
for the aggregate reply, plus one per slot-tick below the reference
21. The worst branch costs seven; a refusal at the same price wins
the tie without touching the plant. This prices the stated fixture,
not production latency, and does not undo lost work.

```sh
cargo run --locked --offline --example governor -- --relay-decision
cargo test --locked --offline --example governor relay_decision
```

The test compares the search with pairs of independently enumerated
literal switch histories. It checks that histories with equal
received prefixes use the same next command and that each selected
branch restores the literal switches before making the decision.
The example uses only the four-notch bank and the small stated
deadline, not an unbounded actuator optimizer.

## Which feedback earned its keep?

Target: 64 units of useful service per tick. Before tick 40 each active slot serves one unit; afterward each serves 0.60. Each controller sees only $e_t=\log(64/\mathrm{service}_t)+\eta_t$ after the stated delay, with the same reproducible disturbance $\eta_t=0.025\sin(0.71t)+0.012\sin(1.77t)$. It does not see the efficiency change or future measurements. All arms start at 64 slots, stay in [16,128], share the same branch map, and may change the requested level by at most a factor $2^{1/16}$ or its reciprocal per tick.

- **Governor:** move one notch in the sign of the error once its magnitude exceeds 0.03. Reversing the last issued direction requires 0.06. Otherwise hold. Hysteresis is memory, not a stability proof.
- **Observe effect:** same rule, but after issuing a move at $t$, wait for a measurement of tick $t+1$ or later. With delay $d$ this first becomes available at $t+1+d$. This tests a consequential distinction: a new report may still describe the state *before* the last action.
- **AIMD:** above the dead zone propose two additional slots; below it propose 90% of the old level. **Proportional:** propose multiplying by $\exp(0.35e)$. Both proposals pass through the same slew and capacity limits. These are stated comparators, not optimum tunings for all plants.

The following table is from the 240-tick run. Settling is the first post-change tick after which *every remaining reading of true service* lies within 5% of target, with at least 20 ticks left. `None` means no such suffix, not “never.” Overshoot is the largest positive excess above target after the change. Tail swing is max minus min service over the last 40 ticks.

| Delay | Policy | Settling ticks | Overshoot | Tail swing |
| ---: | --- | ---: | ---: | ---: |
| 2 | Governor | None | 9.7% | 10.8 |
| 2 | Observe effect | 33 | 1.2% | 0.0 |
| 2 | AIMD | None | 2.2% | 5.4 |
| 2 | Proportional | 13 | 3.1% | 3.6 |
| 18 | Governor | None | 20.0% | 48.6 |
| 18 | Observe effect | None | 0.0% | 4.8 |
| 18 | AIMD | None | 20.0% | 33.0 |
| 18 | Proportional | None | 20.0% | 46.8 |

Waiting for an effect bought a quiet tail on the short-delay plant; the proportional rule settled 20 ticks sooner. At delay 18 the paced rule never reached the target band for long enough within the horizon; the other rules repeatedly spent the entire pool. A hard limit prevents overcommitment while allowing substantial oscillation. A separate [exact delay calculation](common-dial.md) shows why increasing delay can destabilize even a simpler smooth controller.

**Wrong direction of response.** In a third run, service after the change is $0.75\,(64)^2/N$. Forty-eight active slots would exactly reach 64 service units; adding slots instead makes service worse. Every controller finished at 128 slots and **24** service units, with zero tail swing and zero overshoot. Quiet and under budget is not the same as useful. An independent sign check, interventions that identify response, or a policy to withdraw authority on persistent error belongs to the host. The simulation does not certify unattended control of an unknown live system.

**Decision.** Keep the integer dial, sensor model, hysteresis, timing and plant response in the example. Morph already expresses the rates, their composition and the allocation. A real consumer must supply measurements, its goal, and what action a committed unit permits. If branches need independent priorities rather than declared sensitivities, one dial cannot infer them from the aggregate.

## When does changing the step size pay?

Run `cargo run --locked --offline --release --example feedback_population`. The [integer replay](../../../examples/feedback_population.rs) trains on 2,560 synthetic plants, then scores **one unchanged local rule** on 2,560 others. It beats the trained fixed step in some regimes and loses in others; a hard cap held in every regime, including ones where control made the service worse. These are independent simulated plants of one family, not measured services or a billion interacting loops.

**What the controller knows.** The host gives it a service goal $G$, an actuator range $[0,2G]$, a maximum move of $\max(1,\lfloor G/8\rfloor)$ and timestamped integer output. At the start both command and output equal $G$. Move toward the target one unit at first. If two successive nonzero errors have the same sign, double the step up to the allowed maximum; on reversal halve it, rounding down to at least one. After an issued move, wait until an observation can show its effect. This binary rule has no fitted gain, not no assumptions: it presumes more command yields more output. It retains two 32-bit integers (step and last sign) beyond the command and next eligible tick. The simulator separately stores 13 samples for delay; it does not retain the trajectory to run the controller.

**What changes.** Each 96-tick plant has one of 16 goals, four response speeds and delays of 0, 1, 4 or 12 ticks. Training goals are 8 through 128 by eights; test goals are 12 through 132 by eights. The families, not the goal values, are shared. At each tick output moves toward its equilibrium by at most the plant's speed. In seven regimes the equilibrium alternates between 3/4 and 3/2 of the current command (rounded down), spending 48 ticks at each gain. Only the spacing changes. Three controls hold gain at one throughout, cut it to 1/4 midway (goal now unreachable), or reverse the response midway. The controllers see none of those labels.

**What it costs.** Sum absolute service error, charge one per decision, one per gain change, and $\mu$ per unit of actuator travel. Include the travel to restore the initial command after service ends. Train one fixed step (maximum divided by 1, 2, 4, 8 or 16; floor at one) by aggregate bill: 12,800 training trajectories, not billed to test time. Compare holding still, that trained step, the best fixed step per test plant known *afterwards*, and refitting every 16 ticks from the previous block's observed error and paid actions. The refit tries a neighboring divisor and reverses direction when the latest bill does not improve. Comparisons use the same goals, horizons, delays and authority. Larger plants can contribute more to the aggregate; the command also prints wins, ties, losses and the worst plant.

| Move price | Local bill | Hold | Trained fixed | Hindsight fixed | Periodic refit | Local cheaper / tied / dearer vs trained |
|---:|---:|---:|---:|---:|---:|---:|
| 0 | 4,042,307 | 3,954,412 | 3,998,493 | 3,425,803 | 4,320,827 | 894 / 452 / 1,214 |
| 1 | 4,482,931 | 3,954,412 | 4,292,621 | 3,756,097 | 4,182,009 | 648 / 509 / 1,403 |
| 8 | 7,567,299 | 3,954,412 | 4,972,811 | 4,874,597 | 4,999,669 | 140 / 505 / 1,915 |

**Rate and price give different answers.** At $\mu=0$ training chooses the full allowed step. Local costs less in the groups switching every **1, 2 or 4** ticks and more at 8, 16, 24 or 48. At $\mu=1$ training chooses the smallest step. Against that control local wins only at **24 and 48** ticks; at 48 it saves 237,023 error units but adds 41,872 movement units, 758 decisions and 4,973 gain changes, a net saving of 189,420. At $\mu=8$ it loses at **all seven** spacings. These are sampled group comparisons, not a universal crossover frequency.

On a stable plant both active rules achieve zero error, issue no move, and spend 95 decisions each; holding achieves the same result for zero. On the reversed plant with $G=132$, speed 132 and no delay, local costs 5,953 at $\mu=1$ against 2,637 for the trained small step. When the sign is wrong, moving confidently toward the apparent target can be worse than doing nothing. This prices error, decisions and motion, not CPU or human tuning time. The rule uses ordinary integers; it offers no evidence that six coefficients would improve its decisions.
