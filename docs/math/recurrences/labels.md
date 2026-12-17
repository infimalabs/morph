# Recovering source labels from sums and taps

Repairing a sum does not identify its sources. The first calculation assumes five known laws in one orientation; the last one asks which extra readings actually identify labels shared by twelve laws.

## Read one charge from five added histories

**Five charges, one known orientation.** For a sum of all five forward histories apply $\prod_{p\ne q}F_p$. Four components vanish; on the target the result is $E^4\prod_{p\ne q}(q-p)$. At $q=0$ the multiplier is $(2)(1)(-1)(-2)=4$: 13 words recover the target at tick 4 by exact division. Reversing that window recovers tick 8 of the original orientation. This is not a nine-source separator: both orientations at $q=2$ contain the same alternating history. [Charge-bank witness](../../../examples/frame_rulers/charge_bank.rs)

**Repairing the sum is not separating its sources.** The shortest common recurrence is the least common multiple of the laws: it must kill each history even when all other sources are zero. For all nine cubics its degree is $9\cdot3-1=26$: the two golden cubics share $E+1$. Adding the other three laws raises the degree to 29: drift adds two copies of $E-1$, the $(1,-1)$ station adds one more $E+1$, and quadratic golden is already a factor. The alternator $(-1)^t$ can belong to either golden cubic without changing even an infinite sum.

| Aggregate only | First linear check | Repair any one marked hole | Correct one wrong integer of unknown position and size |
|---|---:|---:|---:|
| Nine dial laws | 27 | 28 | 29 |
| All twelve laws | 30 | 30 | 31 |

Lengths are consecutive ticks, with every other reading exact. Slide the common recurrence as in [single-word repair](repair.md#restore-one-reading). On nine laws the first row has zero weight at tick 13; with two rows, errors $-195$ at tick 0 and $+1$ at tick 14 still give the same discrepancy $(195,0)$. Three rows distinguish all positions. On twelve laws the first row has no zero weights but cannot locate an arbitrary error; two rows distinguish all positions. The [aggregate replay](../../../examples/frame_rulers/aggregate.rs) checks nonproportional columns and repairs independently summed signed histories. Passing the linear check does not certify an integer decomposition into the named sources.

## Recover labels with two fixed taps

The twelve laws have 35 independent integer seeds but their sum has rank 29. **Six more scalar readings are necessary and sufficient** if the sources can be tapped *before* summation. Use fixed unit-gain taps: $A=$ forward golden cubic + unity at ticks $0,1,2,3$; $B=$ station $(1,-1)$ at ticks $0,1$. All six are synchronous with the 29 total readings; no exposure is repeated. One additional fixed **integer** tap cannot suffice, even with unlimited time: unity, drift and the station can each carry a constant. The total and one weighted sum impose at most two equations on three integers. For gains $(0,1,2)$ the nonzero amplitudes $(1,-2,1)$ read as silence forever.

**Decode differences, not absolute taps.** Choose any integer split that fits the 29 totals (solve the integer linear system whose columns are the unit-seed histories; reject if none exists). Subtract its predicted taps from the measured taps, calling the differences $A_i,B_i$. Write $s_t=(-1)^t$. Every change preserving the sum is a transfer of a quadratic golden history $g$ and four amplitudes $u,c,v,a$:

| Source | Change to its history |
|---|---|
| Forward golden cubic; quadratic golden | $f=g+vs$; $-g$ |
| Unity; quadratic drift | $u$; $-u-c$ |
| Station $(1,-1)$; reciprocal golden cubic | $c+as$; $-(v+a)s$ |

All others are unchanged. These six seed directions cancel, are independent, and exhaust the $35-29$ dimensional rational kernel. They also generate the integer kernel: read $g$ from quadratic golden, $u$ from unity, $c$ from drift, $v=f_2-f_1-f_0$ (the golden polynomial equals 1 at $-1$), then $a$ from the station. No division in that argument.

The first tap sees $f+u$. Since $f_3=f_0+2f_1$,
$$u=(A_0+2A_1-A_3)/2,\quad f_i=A_i-u,\quad v=f_2-f_1-f_0,\quad g_i=f_i-vs_i.$$
The second sees $c+as$, so $c=(B_0+B_1)/2$ and $a=B_0-c$. For example, tap changes $(0,-4,1,-4)$ and $(-1,3)$ give $(g_0,g_1,u,c,v,a)=(-1,1,-2,1,3,-2)$ despite **no change at any tick of the total**. The [signed replay](../../../examples/frame_rulers/aggregate.rs) covers all six basis exchanges and this mixture.

Both halves must be integral. Thus the six tag differences have index **four for a fixed compatible aggregate**, not index four for all 35 readings together. Two parity conditions are unavoidable for two fixed integer taps: modulo 2 the four constant/alternating transfers are all constant in time, so each tap supplies just one bit on their four-dimensional span. The displayed taps attain that bound. This is an acquisition result, not denoising or a transformation of a single recorded sum.

**One switchable tap.** The same six measurements fit on one extra port in one pass: read $A$ at ticks 0–3, switch once, then read $B$ at 4–5. On differences between compatible splits the station is two-periodic, so $B_4=B_0,\ B_5=B_1$ even if its *absolute* history is not. This schedule retains both parity conditions.

To accept **every** six-integer tag difference, read the forward golden cubic at 0, 1, 2, then unity at 3, drift at 4 and the reciprocal golden cubic at 5. Call the resulting differences $(f_0,f_1,f_2,u,d,r)$. Now $v=f_2-f_1-f_0$, $(g_0,g_1)=(f_0-v,f_1+v)$, $c=-d-u$, and $a=r-v$: the last reading is on an odd tick, where $-(v+a)s_5=v+a$. This is an integer inverse without division. The example above now reads $(2,-2,3,-2,1,1)$. Three switches are minimal for this stronger guarantee with one instantaneous integer-gain port: each distinct setting supplies at most one bit on the four independent constant/alternating transfers modulo 2. With fewer than four settings, a nonzero transfer survives modulo 2 and the integer image cannot be all of $\mathbb Z^6$. The price is switching before ticks 3, 4 and 5 with known timing; neither the six-read count nor the aggregate compatibility requirement changes.

[All recurrence and plastic-number proofs](../algebra.md).
