# When can a traffic ring switch to a shift?

**Look for the last adjacent pair of the less numerous kind.** On a ring with at most half its sites occupied, once no two cars are adjacent the occupancy row shifts right every tick. With more than half occupied, once no two vacancies are adjacent the row shifts left. Pulling a car back into the gap of `101` can invalidate a right shift on the very next tick. The number of ticks until it is safe again depends on the gaps behind the pull, not on the density.

The rule is synchronous: each car moves one site right only if that site was vacant at the start of the tick; the ends of the row touch. This is Rule 184. [Fukś](https://arxiv.org/abs/comp-gas/9703001) gives the finite-ring phases and the size-only settling bound $\lfloor(N-2)/2\rfloor$ for $N\ge2$. [Biham, Hertzberg Rabinovich and Katzav](https://arxiv.org/abs/2605.19023) study stopping times of individual cars from random initial configurations. Here the row and the intervention are given; the host asks when it can replace the update on that particular row, with no change of site coordinates or averaging.

## What certifies the next tick, and the ones after it?

With no adjacent cars, all cars move, preserving their spacing. Conversely, on a mixed row with adjacent cars, take the rightmost car of a block of at least two. Its old site becomes vacant: it moves, but the car behind it cannot enter that previously occupied site. A right shift would leave that site occupied. Each move exchanges a car and a vacancy, so vacancies obey the same rule in the opposite direction. The left-shift certificate follows by the same argument for vacancies. A left-shifting occupancy pattern is not cars driving backwards. At half occupancy, absence of either kind of adjacent pair forces alternation, for which both shifts agree. The all-empty and all-full rows are fixed.

Here is the settling argument in car order, for $1\le m\le N/2$ cars. Write $g_i$ for the number of empty sites in front of car $i$, with indices increasing to the right and wrapping. If $u_i=\mathbf 1[g_i>0]$ is its displacement, then $g'_i=g_i-u_i+u_{i+1}$. With $h_i=g_i-1$ this is

$$
h'_i=\max(h_i,0)+\min(h_{i+1},0).
$$

A zero gap ($h_i=-1$) moves one place towards smaller indices each tick, unless the destination gap has an extra vacancy ($h>0$); then both consume one unit. Extra vacancies stay at their gap index until consumed. There are at least as many extra vacancies as zero gaps, since $\sum h_i=N-2m\ge0$. A zero gap surviving $m-1$ ticks would have visited every other original gap, including every original extra vacancy. Each extra unit there would have had to be consumed by a different zero gap before this survivor arrived, but there are too few other zero gaps. Thus the handoff occurs within $m-1$ ticks. A row with all $m$ cars in one block takes exactly that long: all extra vacancies are in the gap in front of the block, and they clear the zero gaps one per tick. Apply the same proof to the vacancies above half occupancy. Constants need no wait.

The site permutation is a linear extension on all real vectors, but agrees with Rule 184 only on the certified regime (and the fixed constants). Conservation alone does not imply this: on four sites, a car at 0 and a car at 1 each shift alone, but together they end at 0 and 2, not 1 and 2. Even adding disjoint one-car inputs need not commute with the update.

## What does one pull invalidate?

On a certified sparse or alternating row, pull the leading car of `101` one site back (`110`). The gap after the trailing car becomes zero, and the gap after the leading car grows by one. Starting at the zero gap, count gaps backwards to the **first gap with at least two vacancies after the pull**, counting that destination but not the zero gap. If the count is $d$, the shift resumes exactly after $d$ ticks: there is one zero gap, and the changed leading gap guarantees a destination within $m-1$ gaps. At each of those $d$ ticks exactly one car stops: first the trailing car and then its successive predecessors. To jump straight to tick $d$, move each of these $d$ cars $d-1$ sites right from its post-pull position, and all other cars $d$ sites. This computes the handoff row, not just the time.

For example, `1010101010010` and `1010100101010` each have six cars in thirteen sites. Their seven sites from −2 through 4 agree (`1010101`, numbering the displayed strings from 0); in both rows pull the car at 2 back to 1. The first row repairs in two ticks, the second in four. A check of contact at sites 1 and 2 after the first tick already catches the naive shift: it predicts `11`, but the actual rule gives `01`. The density stays six cars in either case. For arbitrarily wide fixed windows, use a larger ring with one extra vacancy beyond alternation. Put it outside the window in two different gaps behind the pull, away from the leading gap that grows. The window and total still match while the backward gap counts differ.

For a caller with the full row, the backward scan reads only as far as the first usable gap, at most one circuit. If only a safe time is required, use $m-1$ without a scan when $m$ is already known. That bound does not supply the row at handoff. With one pull, the scan plus one placement pass supplies it in $O(N)$ site work rather than $O(Nd)$ for full-row updates through tick $d$. A short horizon or a caller that must emit every intervening state can favor direct updates; the jump does not deliver a trace for free. After handoff, any requested site at any later tick is an inverse-shift lookup in the retained row. As with the [host skip contract](../../../program.md#when-may-a-host-skip-a-transition), a change of inputs invalidates the certificate, and requested intermediate observations must still be answered.

**Replay:** `cargo test --locked --offline --test research_witnesses traffic_shift`. The [test](../../../../tests/research_witnesses/traffic_shift.rs) reads each car's destination from the old row. It checks both certificates and the waiting bound on all rings up to ten sites, every legal single pull on their certified sparse rows, and the two thirteen-site examples with the withheld contact.

## Can one traffic tick reveal what every pair missed?

**Wait one tick, then look four sites apart.** On two 36-site rings,
every initial pair reading ties. After one Rule 184 update one ring
never returns `11` at lag four; the other does with probability
$1/36$. A passive shift cannot do this. If the two candidates
are known and a third sensor is available now, the offsets
$\{0,1,4\}$ distinguish them without waiting for an update.

Place [Bloom's two sets](https://doi.org/10.1016/0097-3165(77)90013-9),
$\{0,1,4,10,12,17\}$ and $\{0,1,8,11,13,17\}$, on the rings.
Each preparation has a fresh uniform cyclic origin, fixed through
its read. Sensors know their relative offsets but not the origin;
different preparations cannot be linked. The
[homometry](../../../math/identities/patterns.md#read-a-refined-point-sets-diffraction-from-its-window)
is the input, not the result: the two sets have the same difference
multiset, so their ordered difference counts also agree modulo 36.
The probability of `11` at each lag is its difference count divided
by 36. Together with the two single-site means $6/36$ this fixes
all four pair probabilities. A passive shift only permutes the
uniform origins, leaving this entire law unchanged.

Both rows begin with just one blocked car, at 0. [Fukś's description
of Rule 184](https://arxiv.org/abs/comp-gas/9703001) moves the other five
from the old row, yielding $\{0,2,5,11,13,18\}$ and
$\{0,2,9,12,14,18\}$. Only the second row has a lag-four pair,
from 14 to 18. Neither new row has an adjacent pair, so every later
tick is a right shift and the distinction persists. In the first
original row the three-site event at $\{0,1,4\}$ occurs for one
origin; in the second it never occurs. This is a direct three-site
test for these known candidates, not a general predictor.

Double both the marks' coordinates and the circumference instead.
The equal ordered difference counts are now at even lags; odd lags
have no `11`. The wider spacing removes all initial contacts.
Rule 184 is a right shift from the start on both 72-site rings, and
the pair law stays tied forever. The intervention and its physical
interaction range did not scale with the rows.

### What must a caller keep to predict any next pair?

Write $x_i$ for the old occupancy bit. The new bit is
$f_i=x_{i-1}-x_{i-1}x_i+x_ix_{i+1}$: a car arrives into a vacancy
or stays because its target is occupied in the old row. The product
$f_i f_j$ is the sum of nine signed monomials of order at most
four. When neighborhoods overlap, take the union of required sites
in each monomial ($x_i^2=x_i$). Averaging those monomials over
uniform origins predicts `11` without the initial row or its
identity. The two means use no higher order, so subtraction gives
`01`, `10` and `00`. A caller can keep only the counts needed for
its chosen lag. It needs access to simultaneous sets of up to
four sites to collect those moments directly, not necessarily to
all six sites in the union of the two neighborhoods at once.

**Four is sharp in general.** On a 12-site ring of otherwise
fair independent bits, condition on even or odd parity at
$S=\{0,1,4,5\}$, then hide the origin by uniform translation.
Every assignment on at most three distinct sites retains its
unconditional probability: at least one constrained bit remains
unread. Translation preserves this agreement. To compute the new
lag-four `11`, multiply $f_1 f_5$. The order-four terms on
$\{0,1,4,5\}$ and $\{1,2,5,6\}$ have plus signs. The other
two order-four terms have minus signs and their supports are not
translates of $S$. Each of the two plus supports matches the
randomly shifted $S$ for one origin out of 12. On that match the
all-ones moment is $1/8$ under even parity and zero under odd,
instead of its unconditional $1/16$. Every other term is
unchanged. Before conditioning the two disjoint neighborhoods give
independent new bits of mean $1/2$; hence the new `11` law is
$1/4\pm2/(12\cdot16)$, or $25/96$ versus $23/96$. Lower-order data
cannot predict both answers; a fixed linear combination of pair
statistics would already fail on Bloom's two rows. The nonlinear
update does not add information absent from the full initial state:
it makes a distinction available at a smaller read.

### What does the delayed read cost?

The delayed test uses two simultaneous sensor reads per trial, a
fresh preparation and a controlled traffic tick. The direct Bloom
test uses three simultaneous reads and no tick, with the same
one-origin-in-36 witness rate in the candidate that can produce it.
Estimating the general predictor needs separate samples of the
selected joint moments; acquiring only pairs cannot replace those
samples. A longer delay on these two known rows costs ticks but
does not change the pair probabilities. Pooling multiple offsets of
one preparation is not a set of independent resets.

For the two exact Bloom candidates, one lag-four `11` after the
update excludes the zero-probability row in the noiseless model.
With $s$ independent preparations the other row can still give
no joint hit with probability $(35/36)^s$, below 5% only from
107 trials onward. That is a miss probability conditional on this
candidate, not a confidence claim about an arbitrary unknown row
or a detector with errors.

**Replay:** `cargo test --locked --offline --test research_witnesses traffic_pairs`.
The [test](../../../../tests/research_witnesses/traffic_pairs.rs)
moves cars using only old-row destinations and counts translated
outcomes independently of the signed moment predictor. It checks
all initial pair laws, both dilated trajectories over a circuit,
overlapping neighborhoods, and every one- through three-site
moment of both parity ensembles.
