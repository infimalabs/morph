# Where should the ends of ranges sit when the weights drift?

Run `cargo run --locked --offline --release --example ends`. A line of whole slots is cut into consecutive ranges by weight. When the weights or the length change, placing every end afresh moves ends that had no need to move. Let each end stay until it is more than a slack from its exact place, then move it just inside: the ends stay in order by themselves, and no schedule, even one that knows the future, moves them less. The price is ranges up to twice the slack from their exact shares.

## The setting

Ticks $t=1,\dots,T$. At tick $t$ the line has $L_t\ge0$ whole slots and $B$ ranges with whole weights $w_{t,1},\dots,w_{t,B}\ge0$ whose sum $W_t$ is positive. The **exact place** of end $i$ is

$$x_{t,i}=L_t\,\frac{w_{t,1}+\dots+w_{t,i}}{W_t},$$

so $x_{t,B}=L_t$. Range $i$ is the slots from end $i-1$ up to end $i$, with end $0$ at nought. For a whole **slack** $s\ge1$ the **band** of end $i<B$ is the whole places $e$ with $|e-x_{t,i}|\le s$ and $0\le e\le L_t$; the band of end $B$ is $L_t$ alone. Every band holds a whole place, because $\lfloor x\rfloor$ is within one of $x$.

A **schedule** gives every end a place in its band at every tick. The start is given. Two costs are counted:

- **shift**: $\sum_t\sum_i|e_{t,i}-e_{t-1,i}|$, slots the ends moved across;
- **changed**: at each tick, the slots on both the old and the new line that are in another range than before.

| Rule | Places end $i$ |
|---|---|
| afresh | at the whole place nearest $x_{t,i}$, a half going up, every tick |
| hold | where it was if that is in its band; otherwise at the nearest place in its band |
| recentre | where it was if that is in its band; otherwise at the whole place nearest $x_{t,i}$ |

## What is proved

Statements 1 to 5 hold for every sequence of weights and lengths, every number of ranges, every whole slack $s\ge1$ and every start in which no end is before the end ahead of it. Weights may be nought.

**1. Hold keeps the ends in order.** At one tick the exact places do not decrease along the line, so neither do the lowest places of the bands nor the highest: both are a rounding of $x\mp s$ cut off at $0$ and $L_t$, and the last band is $L_t$, the most any band allows. Hold sets $e_i\leftarrow\min(\max(e_i,\text{low}_i),\text{high}_i)$. That does not decrease when $e_i$, $\text{low}_i$ or $\text{high}_i$ rises, so ends in order before the tick are in order after it.

**2. Hold moves the ends the least any schedule could.** Take one end. Its bands are nonempty ranges of whole numbers and hold moves it to the nearest allowed place only when shut out. That is the rule called Nearest in [the band note](band.md#what-is-proved), whose statement 1 uses nothing else about the ranges: the end rises no more in total, and falls no more in total, than under any other sequence of places in the same bands from the same start. Summing over the ends, hold's shift is at most that of every schedule, ordered or not; by statement 1 hold is itself an ordered schedule. The comparison grants the other schedule every future weight and length.

**3. Slots changed are at most the shift.** Number a slot's range by the ends at or before it. If no end passes a slot, that number is the same before and after. So a slot that changes is passed by an end, and an end that moves $m$ places passes $m$ slots. The two are equal when every passed slot is on both lines and is passed by one end only.

**4. Ranges stay near their shares.** The exact share of range $i$ is $x_i-x_{i-1}$ and its size is $e_i-e_{i-1}$, so any schedule keeps every range within $2s$ slots of its share, and the first and last ranges within $s$, since end $0$ and end $B$ are exact. Afresh has every end in $(x-\tfrac12,x+\tfrac12]$, so every range is less than one whole slot from its share.

**5. An end whose bands share a place moves in at most one direction.** Let $a$ be the greatest lower endpoint and $b$ the least upper endpoint over a nonempty stretch of ticks. If $a\le b$, a held end starting below $a$ can only rise: each move is to a lower endpoint at most $a$, and no upper endpoint is below $a$. It reaches $a$ by the tick whose lower endpoint is $a$. The argument reverses for a start above $b$. Thus its total movement is the distance from its start to $[a,b]$, not necessarily a single move. On an eight-slot line, exact places 2, 5, 6 with slack 2 give bands $[0,4],[3,7],[4,8]$. They share 4, but an end starting at 2 moves twice: $2\to3\to4$.

**6. Recentre can put an end past the next.** Weights $(27,1,12)$ on 20 slots put the exact places at $13.5$ and $14$. With slack 3 and held ends $(10,11)$, the first end is outside its band $[11,16]$ and goes to 14; the second is inside $[11,17]$ and stays at 11. Hold gives $(11,11)$.

## What is measured

Every rule runs the same ticks from the same start. **Shift** follows labeled ends even when they cross. **Changed** counts a slot only when both partitions exist and its owner differs; new or removed slots do not count. **Furthest** is the largest whole-slot distance of a range from its exact share, and **adrift** sums the distances, rounded down separately for each range at each tick. **Crossed** counts ticks without an ordered partition. On those ticks the range sizes and owners are undefined: the program neither sorts the ends nor assigns a negative size. It reports how many ticks the share measures cover and how many transitions have valid partitions on both sides. It does not compare the last partition before a crossing to the first one after it.

**Jitter and a changing length.** Start with weights `[1000,2000,3000,5000,8000]`. Let each weight wobble independently about its baseline for 200 ticks on 1,024 slots. Zero travel requires every starting end to belong to every band; a shared place elsewhere gives the one-way travel of statement 5, not necessarily zero travel.

Now keep those weights fixed and grow the line from zero to 1,024 slots and back, a slot per tick. The final end alone moves 2,048 slots. Each other end must climb to the bottom of its band at the peak and come back; hold moves exactly that far. On such a walk slack saves at most $2s$ per end.

**Small cases against every schedule.** 1,000 made-up cases of 2 to 4 ranges on 6 to 14 slots for 4, 6 or 8 ticks, the weights wandering by up to two a tick and the length by up to one, slack 1 on even cases and 2 on odd. The least is found by trying every list of ordered ends in the bands at every tick.

| | afresh | hold | least of any schedule |
|---|---:|---:|---:|
| shift | 9,595 | 4,831 | 4,831 |
| changed | – | 2,473 | 2,424 |

Hold's shift is the least in 1,000 of 1,000 cases, as statement 2 says it must be. Its changed slots are over the least in 40 cases, by at most 2. Recentre crossed in 46 cases.

## Where it loses

- **The slack is paid in distance from the shares.** Hold leaves a pushed end at the edge of its band. The two ends of a range can each be one slack from their exact positions.
- **Drift one way remains.** On the cap walk each end can save at most twice its slack; increasing slack cannot change the travel of the final end.
- **Slots changed are not always the least.** Statement 2 is about shift. Hold was over the exhaustive least in 40 of the 1,000 small cases, 2,473 against 2,424 in all.
- **It needs the ends it held.** Afresh needs nothing from the tick before. Below a slack of one a band can hold no whole place.
- **A line is not a pool.** Moving one slot from the first of $B$ ranges to the last moves the $B-1$ ends between them. Where ranges need not be consecutive, the question is another one: see [dividing counts](redivide.md).

[Program](../../../examples/ends.rs) · [Rules](../../../examples/ends/rules.rs) · [Tests](../../../examples/ends/tests.rs): bands against the defining inequality on 2,000 made-up ticks and at the largest values; order, the slack and the stay-put rule on 1,500 runs whose weights and lengths jump about; hold's shift against every schedule on 300 small cases at slacks 1 and 2; changed against a slot-by-slot count; the share limits; the walk's closed form; statement 5 on the jitter runs; the example of statement 6. The proofs, not these finite checks, cover every sequence.
