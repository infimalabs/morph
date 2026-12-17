# Where to cut when the two answers cost differently

**Price the two answers before choosing the cut.** To find the first failing change, let a pass cost one unit and a failure two. Give a pass the larger part of the range so a failure rules out more candidates. At full capacity the ratio of the two parts approaches the golden ratio. If both answers cost one, halve instead.

The [example](../../../examples/cost_cut.rs) compares each rule with the least possible worst-case cost. [Capacity](#the-optimum-without-searching) proves that bound. The [file replay](#what-it-buys) distinguishes it from the bill for one search.

```sh
cargo run --offline --release --example cost_cut
cargo run --offline --release --example cost_cut -- find examples/support/snapshot/field-records.txt "calibration checkpoint" 1 2
cargo run --offline --release --example cost_cut -- table 1 2 4096
```

In the [packet model](clock/packet.md) the exponents are the durations of two labels on a wire. Here they are the costs of two possible answers. A search transcript is a word of those answers; the two models therefore share a counting recurrence.

## The model

There are $n$ candidates in order and exactly one is the boundary. A test at a cut returns either the cheap answer, at cost $a$, keeping $k$ candidates, or the dear answer, at cost $b$, keeping the other $n-k$. Both costs are positive integers, with $1\le a\le b$. Nothing else costs anything and every answer is true.

Let $W(n)$ be the least worst-case total cost: $W(1)=0$ and $W(n)=\min_{1\le k<n}\max\bigl(a+W(k),\;b+W(n-k)\bigr)$.

## The optimum without searching

Define the **capacity** $C(t)=1$ for $0\le t<b$ and $C(t)=C(t-a)+C(t-b)$ for $t\ge b$.

**Theorem 1.** $W(n)\le t$ exactly when $n\le C(t)$. So $W(n)$ is the first budget whose capacity reaches $n$.

*Proof.* Induct on $t$. For $t<b$ any test may return its dear answer, which alone costs more than $t$, so only $n=1$ is settled, and $C(t)=1$. For $t\ge b$ and $n\ge 2$, $W(n)\le t$ exactly when some cut has $W(k)\le t-a$ and $W(n-k)\le t-b$. By induction that says $1\le k\le C(t-a)$ and $1\le n-k\le C(t-b)$. Such a $k$ exists exactly when $n\le C(t-a)+C(t-b)$: take $k=\min(C(t-a),\,n-1)$. $\blacksquare$

At a **full size** $n=C(t)$ the cut is forced: $k=C(t-a)$ and nothing else.

The example confirms the theorem by trying every cut of every size up to 4,096 for the four cost pairs, and in its tests for four more pairs up to 600.

**The same count as the packet.** For costs 1 and 2, $C(t)$ obeys the recurrence and the starting values of the number of label words lasting exactly $t$ ticks on the golden clock, so the two are equal. For costs 2 and 3, $C(t)$ equals the number of plastic words lasting $t+2$ ticks. At the byte frame deadlines the counts agree:

```text run=1 from="ranges settled within"
ranges settled within 13 golden and 21 plastic units of cost: 377 and 265, the word counts of the 13- and 23-tick packet frames
```

## The limiting share

Let $x\in(0,1)$ be the solution of

$$x^a+x^b=1,$$

unique because the left side rises from 0 to 2. Write $g=1/x$.

**Theorem 2.** For coprime costs, $C(t-a)/C(t)\to x^a$ and $C(t-b)/C(t)\to x^b$. The forced cuts tend to the shares $x^a$ and $x^b$, and each unit of cost divides the range by $g$ in the limit: $W(n)/\ln n\to 1/\ln g$.

*Proof.* The recurrence has characteristic equation $z^{-a}+z^{-b}=1$, with root $g$. If $|z|\ge g$ is a root, then $1=|z^{-a}+z^{-b}|\le|z|^{-a}+|z|^{-b}\le g^{-a}+g^{-b}=1$. Equality forces $|z|=g$ and makes $z^{a}$ and $z^{b}$ positive reals. The costs are coprime, so $z$ is a positive real, and $z=g$. The root is simple because $z^{-a}+z^{-b}$ has a negative derivative at $g$. Its coefficient is positive: $C(t)\ge c\,g^t$ holds on the first $b$ budgets for $c=g^{-(b-1)}$, and the recurrence preserves it since $g^{-a}+g^{-b}=1$. Hence $C(t)=K g^t(1+o(1))$ with $K>0$, and the ratios follow. $\blacksquare$

**Theorem 3.** No cut gains more per unit of cost. With the candidates equally likely, a cut that gives the cheap answer a share $s$ gains $H(s)=-s\ln s-(1-s)\ln(1-s)$ at mean cost $sa+(1-s)b$, and

$$H(s)\le\bigl(sa+(1-s)b\bigr)\ln g,$$

with equality only at $s=x^a$. Consequently every strategy has mean cost at least $\ln n/\ln g$.

*Proof.* $x^a$ and $x^b$ are two shares summing to one, so Gibbs' inequality gives $H(s)\le -s\ln x^a-(1-s)\ln x^b$, with equality only when $s=x^a$. For the consequence, induct on $n$: a first cut with $s=k/n$ has mean cost $sa+(1-s)b+sM(k)+(1-s)M(n-k)\ge\bigl(H(s)+s\ln k+(1-s)\ln(n-k)\bigr)/\ln g=\ln n/\ln g$. $\blacksquare$

For costs 1 and 2, the information bound at a million candidates is $\ln(10^6)/\ln(\phi)\approx28.7098$. Compare it to the finite tree’s `mean: best` below; a lower bound need not be attained.

### Which costs give which split

| Costs | Equation | Cheap share | Divides the range by | Cut odds from the library | Limit cost per doubling: share cut, halving worst case, halving mean |
| --- | --- | --- | --- | --- | --- |
| 1 and 1 | $2x=1$ | 0.500000 | 2 | unity | 1, 1, 1 |
| 1 and 2 | $x+x^2=1$ | **0.618034, golden** | 1.618034 | golden station | 1.4404, 2, 1.5 |
| 2 and 3 | $x^2+x^3=1$ | **0.569840, plastic** | 1.324718 | plastic station | 2.4650, 3, 2.5 |
| 1 and 3 | $x+x^3=1$ | 0.682328 | 1.465571 | supergolden station, twice | 1.8134, 3, 2 |

The odds between the two shares are $x^a/x^b=g^{\,b-a}$. The example builds them from `CubicStep`, checks them against a direct solution of the equation to $10^{-12}$ in the logarithm, turns them into shares with `split::shares`, and places the cut with `Weights::ends`.

The whole five-station family $r^3=1+qr$ is a cost equation. For a charge $q\ge 0$, dividing by $r^3$ and writing $x=1/r$ gives $qx^2+x^3=1$: $q$ answers of cost 2 and one of cost 3. For $q<0$ the forward factor itself satisfies $|q|x+x^3=1$: $|q|$ answers of cost 1 and one of cost 3. Charge $+1$ is the pair 2 and 3, charge $-1$ is the pair 1 and 3, and charge 0 is a test with a single answer, which learns nothing. Charges $\pm2$ describe tests with three answers. This example did not run those.

## Rounding the share: exact at the stations, and where that ends

The fixed-share rule cuts every range of $n$ at the whole number nearest to $n x^a$. Let the **remainder** at budget $t\ge b$ be $d(t)=x^aC(t)-C(t-a)$: how far the forced cut at a full size sits from the share. Since $x^a+x^b=1$, also $x^bC(t)-C(t-b)=-d(t)$.

**Theorem 4.** If $|d(t)|<\tfrac12$ at every budget $t\ge b$, the fixed-share rule attains $W(n)$ at every size.

*Proof.* Take $n\ge2$ and $t=W(n)$, so $C(t-1)<n\le C(t)$, and let $k$ be the nearest whole number to $nx^a$. Then $nx^a\le C(t)x^a=C(t-a)+d(t)<C(t-a)+\tfrac12$, so $k\le C(t-a)$. Also $n-k\le nx^b+\tfrac12\le C(t-b)-d(t)+\tfrac12<C(t-b)+1$, so $n-k\le C(t-b)$. Both parts are nonempty, because each cap is at most $C(t-1)<n$. By Theorem 1 the parts can be settled within $t-a$ and $t-b$, and by induction on the size the rule does so. $\blacksquare$

The remainder obeys the capacity recurrence and has no part along $g$, because $x^ag^t-g^{t-a}=0$. It is carried entirely by the **other** roots.

- **Costs 1 and 2.** Binet's formula gives $d(t)=(-1/\varphi)^t/\varphi$, so $|d(t)|=\varphi^{-(t+1)}\le\varphi^{-3}=0.2361$.
- **Costs 2 and 3, and 1 and 3.** The other roots are one complex pair with product $1/g$ and sum $\sigma-g$, where $\sigma$ is 0 and 1 respectively. So $d(t+2)=s\,d(t+1)-m\,d(t)$ with $s=\sigma-g$ and $m=1/g$, and the form $E(t)=d(t+1)^2-s\,d(t+1)d(t)+m\,d(t)^2$ satisfies $E(t+1)=mE(t)$ exactly. Completing the square, $d(t)^2\le E(t)/(m-s^2/4)$. From the first budget on, $|d(t)|\le\sqrt{E(3)/(m-s^2/4)}$, which is **0.4359** for the plastic pair ($d(3)=d(4)=2x^2-1$) and **0.4008** for the supergolden pair ($d(3)=2x-1$, $d(4)=3x-2$).

So for the three station pairs the rounded share cut has the optimal worst case **at every size**. A test checks the Binet value, the invariant $E(t+1)=mE(t)$ and both envelopes.

The all-size proof is for rounding the **real** share. `Weights::ends` rounds the exact product of the integer size and a **represented** binary64 cut; an error of $\epsilon$ in the cut changes that product by $n\epsilon$. The demo checks the implemented worst-case costs against capacity for every size through 1,000,000. It does not certify a larger binary64 horizon. The rounding rule also matters: rounding the golden share down first costs more than the optimum at size 3, rounding up at size 5.

### What is observed, not proved

**At prices 3:4, the rounded cut first loses at 32 candidates.** A budget of 19 leaves room for $C(16)=17$ candidates after the cheap answer and $C(15)=15$ after the dear one. Rounding gives the cheap side 18, one too many. The search now needs 20 units in the worst case. Compare sizes 31 and 32 with `cargo run --locked --offline --release --example cost_cut -- table 3 4 40`.

The sweep compares the worst bill with capacity and the mean bill with the tree grown by splitting its cheapest leaf. It checks the latter construction exhaustively at small sizes. A miss in the rounding bound need not mean a loss in the search, as 1:5 shows:

```text run=1 from="every other pair of coprime" rows=0-4
every other pair of coprime costs up to 8, sizes 2..=1000000
  1:4 divides by 1.380278: worst case never above the best; mean never above the best; forced cut always within 0.4490 of the share
  3:4 divides by 1.220744: worst case above the best at 102373 sizes from 32, most 1.0000 at 32; mean above the best at 241437 sizes from 32, most 0.0312 at 32; forced cut half a unit or more from the share at 112 of 137 budgets, first budget 19 (size 32)
  1:5 divides by 1.324718: worst case never above the best; mean never above the best; forced cut half a unit or more from the share at 1 of 97 budgets, first budget 5 (size 2)
  2:5 divides by 1.236506: worst case above the best at 32356 sizes from 120, most 1.0000 at 120; mean above the best at 60559 sizes from 120, most 0.0083 at 120; forced cut half a unit or more from the share at 96 of 129 budgets, first budget 25 (size 120)
```

At a full size $n=C(t)$, compare the **issued cut** to the forced cut $C(t-a)$. A different cut cannot settle the range within budget $t$. The issued cut rounds to nearest (ties to even) and clamps to $[1,n-1]$. A remainder over half a unit makes the unadjusted nearest integer wrong; clamping can still restore the forced cut. At exactly half a unit the tie rule decides. A forced root cut alone does not certify the rule's choices deeper in the tree. The `first budget` and `worst case above the best` fields distinguish these two tests.

That is the same three-way split as in the [exchange note](../phase/salem/exchange.md). The remainder **shrinks** when every other root lies inside the unit circle, which makes $g$ a Pisot number: the golden, supergolden and plastic factors, and the factor for costs 1:4 above. It **turns without shrinking** for costs 1:5, where $X^5-X^4-1=(X^2-X+1)(X^3-X-1)$ carries the plastic factor beside two roots on the unit circle; the smallest full size illustrates why clamping matters. It **grows** when another root lies outside. For a factor below the [Pisot lower bound](../handbook/scales.md#pisot), another root lies on or outside the circle. The scan is not a proof that every such pair misses.

To guarantee the least worst-case cost at any positive whole tariff, take $t$ to be the first budget with $C(t)\ge n$. For $n\ge2$, any nonempty split with $k\le C(t-a)$ and $n-k\le C(t-b)$ is then optimal if its branches use their budgets. At a larger $t$ the same inequalities only promise that the split fits. With prices 2 and 3 and three candidates, either first split fits budget 6, but budget 5 requires putting two candidates on the cheap side.

## What it buys

For each tariff the three columns under `worst` and `mean` are the optimum, share cut and halving. The row is the largest range in the sweep; the lines below it give the largest excess anywhere in the sweep.

```text run=1 from="costs 1:1," rows=0-2,8-11
costs 1:1, cut odds unity: the cheap answer keeps 0.500000; one unit of cost divides the range by 2.000000
  every cut tried at sizes 2..=4096: the capacity rule and the cheapest-leaf tree agree at every size
     size   worst: best share half     mean: best      share       half
  1000000            20    20   20        19.9514    19.9514    19.9514
  worst case, sizes 2..=1000000: share cut never above the best; halving never above the best
  mean, sizes 2..=1000000: share cut never above the best; halving never above the best
  full sizes below 2^40: forced cut always within 0.0000 of the share
```

```text run=1 from="costs 1:2," rows=0-2,8-11
costs 1:2, cut odds golden: the cheap answer keeps 0.618034; one unit of cost divides the range by 1.618034
  every cut tried at sizes 2..=4096: the capacity rule and the cheapest-leaf tree agree at every size
     size   worst: best share half     mean: best      share       half
  1000000            30    30   39        28.8217    28.8217    29.8364
  worst case, sizes 2..=1000000: share cut never above the best; halving above the best at 999986 sizes from 8, most 10.0000 at 786432
  mean, sizes 2..=1000000: share cut never above the best; halving above the best at 999990 sizes from 8, most 1.0678 at 524288
  full sizes below 2^40: forced cut always within 0.2361 of the share
```

```text run=1 from="costs 2:3," rows=0-2,8-11
costs 2:3, cut odds plastic: the cheap answer keeps 0.569840; one unit of cost divides the range by 1.324718
  every cut tried at sizes 2..=4096: the capacity rule and the cheapest-leaf tree agree at every size
     size   worst: best share half     mean: best      share       half
  1000000            51    51   59        49.2382    49.2382    49.7878
  worst case, sizes 2..=1000000: share cut never above the best; halving above the best at 999976 sizes from 12, most 9.0000 at 393216
  mean, sizes 2..=1000000: share cut never above the best; halving above the best at 999983 sizes from 12, most 0.6109 at 786432
  full sizes below 2^40: forced cut always within 0.2905 of the share
```

```text run=1 from="costs 1:3," rows=0-2,8-11
costs 1:3, cut odds supergolden twice: the cheap answer keeps 0.682328; one unit of cost divides the range by 1.465571
  every cut tried at sizes 2..=4096: the capacity rule and the cheapest-leaf tree agree at every size
     size   worst: best share half     mean: best      share       half
  1000000            38    38   58        36.3290    36.3290    39.7214
  worst case, sizes 2..=1000000: share cut never above the best; halving above the best at 999995 sizes from 4, most 21.0000 at 524288
  mean, sizes 2..=1000000: share cut never above the best; halving above the best at 999996 sizes from 4, most 3.3938 at 999424
  full sizes below 2^40: forced cut always within 0.3647 of the share
```

The saving is in the **guarantee**. In the limit the worst case falls by 28.0%, 17.8% and 39.6% against halving. The mean falls by only 4.0%, 1.4% and 9.3%, because halving already gains one full bit per test and merely pays for it unevenly.

At the three unequal station tariffs, the corresponding cut ties the proven optimum: zero excess, the ideal bill. Halving is a different comparator. There is no saving to claim over an optimum that the cut attains.

**One search or a guarantee?** In the [field records](../../../examples/support/snapshot/field-records.txt), ask whether the first $m$ lines contain `calibration checkpoint`. A miss costs one and a match two. Both rules find line 221. The golden cut pays 13 rather than 17. Plant the boundary at every possible line instead: the worst bills are 15 and 19. Only the first reaches the capacity bound.

```text run=2 from="examples/support/snapshot/field-records.txt:" rows=0-3
examples/support/snapshot/field-records.txt: 846 lines, first line containing "calibration checkpoint"; costs 1:2
  share cut: line 221 after 5 cheap and 4 dear tests, cost 13, lines requested 1996, inspected 1862; over every possible line: worst 15, mean 14.1123
  halving  : line 221 after 3 cheap and 7 dear tests, cost 17, lines requested 2556, inspected 2195; over every possible line: worst 19, mean 14.4835
  least possible worst case for 846 lines: 15
```

## Where it loses

**Wrong prices.** At a million candidates, equal prices make halving optimal: its worst cost is 20 against 28 for the golden cut. Each row charges every rule the same two prices.

```text run=1 from="the wrong rule" rows=0-4
the wrong rule for the costs, size 1000000: worst case / mean
  true costs 1:1: unity 20/19.95; golden 28/20.73; plastic 24/20.24; supergolden twice 35/22.01
  true costs 1:2: unity 39/29.85; golden 30/28.82; plastic 33/29.00; supergolden twice 36/29.17
  true costs 2:3: unity 59/49.81; golden 58/49.55; plastic 51/49.24; supergolden twice 71/51.17
  true costs 1:3: unity 58/39.76; golden 45/36.91; plastic 49/37.75; supergolden twice 38/36.33
```

### What if the expensive answer swaps sides?

**Mirror the cut, not the price.** At each cut, charge the actual
left and right prices. Reflecting a whole search tree exchanges the
prices without changing its worst bill. At sizes 2 through 64, giving
the cheaper side the golden share ties the optimum under both `1:2`
and `2:1`. At `1:1`, halving ties the optimum instead.

The table tries every cut for the optimum and follows each fixed rule
through to one candidate. Each left cut rounds to nearest, ties to even,
then clamps to keep both sides nonempty. This comparison rounds even
for halving (the larger replay above gives the cheap side the extra
candidate at odd sizes). “First different” compares the left cut to
halving; a changed cut alone is not a cost difference.

| Left:right prices | Rule | First different cut (size: half → rule) | First excess bill (size: optimum → rule) | Bill at 64 |
| --- | --- | --- | --- | --- |
| 1:2 | Half | — | 5: 4 → 5 | 12 |
| 1:2 | Golden share left (cheaper) | 5: 2 → 3 | — | 10 |
| 1:2 | Golden share right | 3: 2 → 1 | 3: 3 → 4 | 16 |
| 2:1 | Half | — | 3: 3 → 4 | 12 |
| 2:1 | Golden share left | 5: 2 → 3 | 3: 3 → 4 | 16 |
| 2:1 | Golden share right (cheaper) | 3: 2 → 1 | — | 10 |
| 1:1 | Half | — | — | 6 |
| 1:1 | Golden share left | 5: 2 → 3 | 8: 3 → 4 | 8 |
| 1:1 | Golden share right | 3: 2 → 1 | 8: 3 → 4 | 8 |

At size 3, nearest-even halving keeps two on the left. That is optimal
under `1:2` but costs one more under `2:1`. At `1:1` a mirrored cut can
take the opposite side without changing the bill; both golden rules
first lose only at size 8, when a half reaches the optimum in three steps.

Replay: `cargo test --locked --offline --example cost_cut reversing_prices`.

**Nonuniform prior.** When recent candidates are more likely, the golden cut by position loses to halving by position. Cutting by probability mass lowers the mean cost here, but the optimal tree still does better.

```text run=1 from="recent-heavy prior" rows=0
recent-heavy prior over 256 places, costs 1:2: expected cost best 10.0584; share of mass 10.0746; half of mass 10.5984; share of places 11.6320; half of places 10.9253
```

**Work outside the tariff.** In the file result, `lines requested` totals the prefix lengths; `inspected` stops early on a match. Neither includes file loading, validation or planted boundaries. Optimal answer cost gives no guarantee about either line count.
- **Unreliable answers.** One wrong answer discards the true candidate for good. The search has no redundancy; repeated tests and a stopping rule are a different problem, in the [evidence example](../../../examples/evidence.rs).
- **Costs off the stations.** A rounded share can miss even in the worst case, as the coprime-cost examples show. The capacity table does not.

## When does changing the cut pay?

Suppose the host announces the two answer prices at each remaining range, before the cut. The search knows neither the target nor later prices. It can halve, use golden, or choose between **two** plastic cuts, in either orientation. The same base solves two [limiting share equations](#the-limiting-share):

$$\rho^{-2}+\rho^{-3}=1,\qquad \rho^{-1}+\rho^{-5}=1.$$

The short cut corresponds to costs $2:3$, the long to $1:5$. Both follow from $\rho^3=\rho+1$, since $\rho^5=\rho^3+\rho^2=1+\rho+\rho^2=1+\rho^4$. Exchanging left and right cannot turn one cut into the other.

Split positions or the mass of completed answers, giving both rules the same history. If the range has no observed mass, use positions. With $n>1$ candidates keep $1\le k<n$ even if rounding a quantile would empty one side. Either answer then shrinks the range.

On the same targets and price schedule, let $F$ and $M$ be the answer costs for a fixed and a switching rule. Charge $p$ for each of $s$ changes of shape. The switcher pays $M+ps$, so it saves exactly when **$F-M>ps$**. Equality ties, even if the switcher asked fewer questions. A query can change shape several times or never. This comparison prices completed paths; the current prices alone do not reveal the saving in advance.

## Can the price change after every answer?

**Fourteen ticks still suffice for 37 candidates.** Before each cut the
host quotes the two reply times, $2:3$ or $1:5$, in either order. The
quote holds for that cut only. With fewer than five ticks left the host
must quote $2:3$. Charge only for the answer received. Drop that last
price promise and the guarantee slips to **16 ticks**.

For example, an issuer has an exact credit word. You know only that it
lies in the bottom 37 of 64 equal cells. Which cell did it start in?
If you control the shares, the experimental [grant reader](../handbook/checkpoints.md#can-this-checkpoint-outlast-its-promise)
can put a one-unit payment boundary at any interior cell edge. Each
payment changes the balance but preserves order within the surviving
cells. The goal is the opening cell, not the 58 bits inside it.

Write $C$ for the [capacity](#the-optimum-without-searching) at fixed
costs $2:3$. Starting at tick zero it is
$1,1,1,2,2,3,4,5,7,9,12,16,21,28,37$.
For $t\ge5$ the same integers fit **both** quotes:

$$C(t)=C(t-2)+C(t-3)=C(t-1)+C(t-5).$$

Expand $C(t-1)$ and use $C(t-4)+C(t-5)=C(t-2)$.
So give the side costing $a$ exactly $C(t-a)$ candidates at full
capacity. Each answer leaves the same problem with less time. Induction
gives the guarantee without knowing the next quote. The host can always
quote $2:3$, so a 38th candidate fails. At full capacity moving even one
candidate across the cut overloads that side. It is the **count** that
is forced, not a rounded limiting proportion.

Here are two possible starts. B keeps the left side, A the right.
To finish separating the three groups, quote $(2,3)$ on the second cut:

| First prices (B, A) | First cut | First 16 | Middle 12 | Last 9 |
|---|---|---|---|---|
| $(3,2)$ | $16+(12+9)$ | B: 3 | AB: 4 | AA: 5 |
| $(1,5)$ | $(16+12)+9$ | BB: 3 | BA: 4 | A: 5 |

The middle arrives with ten ticks left in either case. It takes a
different share to ask the same next question: `AB` and `BA` leave the
live credits at opposite ends. If the second quote differs from $(2,3)$,
the groups may change but the deadline holds.

**Why two extra ticks?** If the host can still quote $1:5$ at the end,
no cut is safe below five ticks. The guaranteed counts at five and six
are both two: either quote permits one cut, and $2:3$ prevents a third
candidate. Thus through six ticks the counts are $C(t-2)$ for $t\ge2$.
From seven onward both identities apply to that shifted table, so the
shift persists by induction. The growth rate alone misses it.

**When can I drop the last winner?** Suppose you get the live word
and surviving width, not the opening cell. After at least three ticks
at full capacity, $C(t-3)\le C(t)/2$ for initial budget $t\ge3$.
For equal cells the live interval now fits in half the word space:
its [end is readable from the high bit](../handbook/scales.md#can-a-live-word-carry-its-own-address).
Two ticks can fail. Give each of 37 cells width $u=13\cdot2^{55}$.
Either orientation of $2:3$ can leave 21 cells after the cheap answer.
Live word $D-21u$, with $D=2^{64}$, fits both ends: offset zero at the
top or $D-21u$ at the bottom. Cutting after 12 cells pays opposite
recipients. Here the opening intervals differ; knowing which 21 survived
would already settle it.

[Replay the prices and receipts](../../../tests/credit/archive.rs):
`cargo test --locked --offline --no-default-features --features experimental-grants --test credit_handbook credit_range`.

## Does the library need anything?

No. `CubicStep` supplies the base of the cost equation, `split::shares` the two shares, `Weights::ends` the nearest whole cut, and `Partition::locate` the place that holds a given unit of probability mass. Nearest rounding, which `Weights::ends` already does, is the rounding the proof needs.
