# Where should a size sit inside its tolerance?

Run `cargo run --locked --offline --release --example band`. When demand pushes a pool outside tolerance, where should its size go? To start and stop the fewest workers, move to the nearest allowed size: even the oracle cannot do better. To limit how often the size changes, move to the middle of the sizes still allowed. That rule has the best worst-case factor for deterministic rules without foresight, but need not win on a given demand. Moving back onto the demand has neither guarantee.

## The setting

Ticks $t=1,\dots,T$. A whole-number demand $d_t\ge0$ arrives and the size $n_t$ must lie in the allowed range

$$A_t=[\max(0,d_t-u),\ d_t+v],$$

at most $w=u+v+1$ whole numbers. The start $n_0$ is given. A **schedule** is any $n_1,\dots,n_T$ with $n_t\in A_t$. A **rule** fixes $n_t$ from $n_0$ and $d_1,\dots,d_t$ alone. Two costs are counted separately:

- **started** $S=\sum_t(n_t-n_{t-1})^+$ and **stopped** $D=\sum_t(n_{t-1}-n_t)^+$;
- **changes** $E$, the number of ticks with $n_t\ne n_{t-1}$.

A **stretch** is cut from the demand alone. From tick 1, a stretch continues while some size is allowed at every one of its ticks; $K$ is the range of those sizes, and it only narrows. The first tick whose range misses $K$ starts the next stretch. $P$ is the number of stretches.

Every rule holds while $n_{t-1}\in A_t$. Otherwise:

| Rule | Goes to |
|---|---|
| Centre | the demand $d_t$ |
| Nearest | the end of $A_t$ nearest to $n_{t-1}$ |
| Middle | the middle of $K$, the lower of two |

## What is proved

Statements 1 to 3 hold for every demand sequence, every start and every band. They use only that each $A_t$ is a nonempty range of at most $w$ whole numbers.

**1. Nearest starts no more workers and stops no more workers than any schedule.** Let $g$ be Nearest and $o$ any schedule from the same start. Claim: $S_g+(o_t-g_t)^+\le S_o$ after every tick. It holds at the start. Write $x^+ + y^+\ge(x+y)^+$.

- Nearest holds: $(o_t-g)^+\le(o_{t-1}-g)^++(o_t-o_{t-1})^+$, and the last term is what $o$ just started.
- Nearest rises to the lowest allowed size $g_t\le o_t$: what it starts and the new gap add up to $o_t-g_{t-1}$, the same quantity, bounded the same way.
- Nearest falls to the highest allowed size $g_t\ge o_t$: the left side is $S_g$ alone, which was already at most $S_o$.

So $S_g\le S_o$; mirror the sizes for $D_g\le D_o$. Nearest therefore minimises $aS+bD$ for every $a,b\ge0$ at once, the oracle included, with nothing to tune.

**2. Every schedule changes at least $P-1$ times.** No size is allowed at every tick of one stretch and at the first tick of the next, so a schedule changes somewhere after the first tick of the one and no later than the first tick of the other. These windows do not overlap.

**3. In one stretch Middle changes at most $f(w)=\lfloor\log_2 w\rfloor+1$ times and Nearest at most $w$ times.** Middle, once placed among $m$ sizes of $K$, has at most $\lfloor m/2\rfloor$ of them on either side. It moves again inside the stretch only when $A_t$ shuts it out; $A_t$ is a range, so the new $K$ lies on one side. The counts at its placements are at most $w,\lfloor w/2\rfloor,\lfloor w/4\rfloor,\dots$ and each is at least one. If it enters the stretch already allowed it has not yet changed; once shut out it is placed among at most $w-1$ sizes and the halving starts there. For Nearest take a size $p$ allowed all stretch: every move goes toward $p$ and never past it, and after the stretch's first tick it is within $w-1$ of $p$.

With statement 2, $E_{\text{middle}}\le f(w)\,(E_o+1)$ and $E_{\text{nearest}}\le w\,(E_o+1)$ for every schedule $o$.

**4. No deterministic rule can promise a smaller factor than Middle.** Fix any horizon $T$. Choose the first full band with lower endpoint above the given start and at least $Tw$. Both schedules must change at least once. Each subsequent band has $w$ sizes and its lower endpoint moves by at most $w$ per tick, so all can be realised by nonnegative demands without clipping. The first size a rule picks belongs to the first intersection $K$.

If the held size belongs to $K$ and $|K|=m>1$, present the $w$ sizes immediately above or below it, choosing the larger surviving side. This forces a move and leaves at least $\lfloor m/2\rfloor$ sizes in $K$. If the held size is outside $K$, present a band starting at $\min K$ when the size is below $K$, or ending at $\max K$ when it is above. This forces a move without discarding **any** candidate, even if the rule leaves $K$ again. When the rule holds the sole remaining candidate, exclude it to start the next stretch.

Every tick after the first forces a move. Each completed stretch accounts for at least $\lfloor\log_2 w\rfloor$ eliminations and one move into the next stretch. Thus $E\ge f(w)(P-1)$. The oracle needs at most $P$ changes: choose one common size for each stretch. Even if a rule never re-enters $K$, its moves still count, so for $T>1$ the ratio is at least $E/(1+E/f(w))$, tending to $f(w)$ or better as the horizon grows. For a deterministic rule this constructs a replayable demand sequence; it is not a lower bound against random choices on a demand fixed in advance.

**5. Centre has no limit.** With $u=v=h\ge1$ let demand alternate between $q$ and $q+h+1$. Centre moves $h+1$ workers on every tick. Each of the sizes $q+1,\dots,q+h$ is allowed throughout.

| Rule | Started and stopped | Changes per stretch, at worst |
|---|---|---|
| Nearest | least possible, always | $w$, reached on a steady rise |
| Middle | no bound proved | $\lfloor\log_2 w\rfloor+1$, the least any rule can promise |
| Centre | no limit | no limit |

## What is measured

Every rule starts at the first demand, with $u=v$ the tolerance. **Least** is found by trying every allowed size at every tick, once for each cost; the two may need different schedules.

The generated files supply eight lines per file per tick. The report compares workers moved with ticks changed: each has its own oracle minimum. The rising and fluttering controls isolate the two costs:

```text run=1 from="creep:" rows=0-2,7
creep: demand rises by one a tick for 240 ticks, from 100
                          started and stopped            ticks the size changed           worker-ticks above / below demand
  tolerance     least  centre nearest  middle     least  centre nearest  middle          centre       nearest        middle
          4       235     235     235     236        27      47     235     105        0 /  480      0 /  950      0 /  663
```

```text run=1 from="flutter:" rows=0-2,7
flutter: demand alternates between 100 and one more than the tolerance above it, 240 ticks
                          started and stopped            ticks the size changed           worker-ticks above / below demand
  tolerance     least  centre nearest  middle     least  centre nearest  middle          centre       nearest        middle
          4         1    1195       1       2         1     239       1       1        0 /    0    119 /  480    238 /  360
```

For each tolerance, the adversary in statement 4 builds a different demand against each rule. Each ratio compares changes on the **same** demand:

```text run=1 from="each rule against" rows=5,7-8,10,14
  tolerance  sizes  conceded            centre           nearest            middle  middle's stretches
          1      3         2           999 / 1         999 / 333         999 / 500                 500
          2      5         3           999 / 1         999 / 200         999 / 333                 334
          4      9         4           999 / 1         999 / 111         999 / 250                 250
          8     17         5           999 / 1          999 / 59         999 / 200                 200
```

Now replay each of the three adversaries on **all** the rules. A demand built to force one rule to move can be harmless to another.

```text run=1 from="the three demands built"
the three demands built at tolerance 4, each replayed on every rule: changes (started and stopped)
  built against              least          centre         nearest          middle
  centre                     1 (1)      999 (4995)           1 (1)           1 (2)
  nearest                111 (999)      200 (1000)       999 (999)       444 (999)
  middle                250 (2245)      250 (2246)      999 (2245)      999 (2245)
```

## When up and down cost differently

Let a change up cost $a$ and a change down cost $b$, whatever the distance. Hold one of $k$ sizes still allowed with $i$ of them below it. A fall in demand that shuts the held size out leaves at most those $i$ and costs $b$; a rise leaves at most the $k-1-i$ above and costs $a$. The least that forced changes can cost before the stretch ends, at worst, is

$$V(k)=\min_{0\le i<k}\max\bigl([i>0]\,(b+V(i)),\ [k-1-i>0]\,(a+V(k-1-i))\bigr),\qquad V(0)=V(1)=0.$$

The most sizes a budget $t$ settles is $N(t)=1+N(t-a)+N(t-b)$, with $N(t)=0$ below zero. A placement fits that budget precisely when the number below it is at most $N(t-b)$ and the number above is at most $N(t-a)$. At **full capacity** $k=N(t)$ both sides must be full: the unique placement has $N(t-b)$ sizes below. For the coprime positive costs tested here, the generating function of $N$ is $1/[(1-z)(1-z^a-z^b)]$. Its smallest-modulus pole is simple and unique: equality in the triangle inequality forces $z^a$ and $z^b$ both positive real there, and $\gcd(a,b)=1$. Thus $N(t)$ is asymptotic to a positive constant times $\lambda^t$, with $\lambda^{-a}+\lambda^{-b}=1$. At full capacity the shares below and above tend to $\lambda^{-b}$ and $\lambda^{-a}$; with up : down of 1 : 2, $\lambda$ is the golden ratio.

At **less than full capacity**, optimal places need not approach that split. With up : down of 1 : 2, take $k=N(t-1)+1$. Budget $t-1$ cannot cover $k$, but holding the lowest size fits budget $t$: an upward change leaves all $N(t-1)$ other sizes and costs one. Zero below is optimal for arbitrarily large $k$, not just a small-size rounding effect.

The program uses the full-capacity limiting shares as a rule for **all** counts: `split::from_weights` on the two powers, `split::shares`, and the first of `Weights::ends` on $k-1$. It follows that cut at every step and compares its cost with $V$ at each size from 2 to 4,096.

```text run=1 from="up : down  forced"
  up : down  forced at 3 5 9 17      halfway dearer    share cut dearer  share cut misplaced
      1 : 2             2 3 4 5           4083 by 6              0 by 0  none
      2 : 1             2 3 4 5           4094 by 8              0 by 0  none
      2 : 3             3 5 7 9           4073 by 5              0 by 0  none
      3 : 2             3 5 7 9           4093 by 8              0 by 0  none
      1 : 3             2 3 5 6          4092 by 12           4075 by 1  [3]
    full-policy misses: all counts 2..=4096 except 2 4 6 7 13 19 20 41 60 61 129 189 190 406 595 596 1278 1873 1874 4023
      3 : 1             2 3 5 6          4095 by 15           4075 by 1  [3]
    full-policy misses: all counts 2..=4096 except 2 4 6 7 13 19 20 41 60 61 129 189 190 406 595 596 1278 1873 1874 4023
```

**Misplaced** tests just the first cut, assuming optimal choices afterwards. With up : down of 1 : 3, holding the lowest of three sizes avoids an expensive downward move; mirroring gives the opposite end at 3 : 1. Correcting just that placement makes the recursive rule optimal throughout the tested range. The exception lists above give the sizes where even the uncorrected rule ties. These are within-stretch costs, not measurements on the file demand.

## Where each rule loses, and what is outside

- **Nearest** rides the end of the band. Compare its change count with least on the steady rise, and add its above/below columns to see the distance from demand.
- **Middle** moves more workers than Nearest on the files at tolerance four. Its promise concerns the worst change count, not worker travel.
- **Centre** is beaten without limit by a flutter one wider than the tolerance, on both costs.
- No rule here is best on both costs, and whether one rule can be near the best on both is not studied.
- A limit on how fast the size may change is outside: the band can then be out of reach. [Ramps under a deadline](pace.md) covers that side. So are start-up delay, costs that mix count and distance, and demand that is measured with error.

[Program](../../../examples/band.rs) · [Rules](../../../examples/band/rules.rs) · [Tests](../../../examples/band/tests.rs): statement 1 and the two per-stretch limits on all 15,625 six-tick demands below five, nine bands and seven starts, and on 2,000 wandering ticks at tolerances 0 to 8; the search for least against every schedule one by one on four-tick demands; the built demands; $V$, found by trying every place, against $N$ for seven cost pairs to 4,096 sizes, and the share cut against $V$. The proofs, not these finite checks, cover every demand.
