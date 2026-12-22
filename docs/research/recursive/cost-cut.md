# Where to cut when the two answers cost differently

**Price the two answers before choosing the cut.** To find the first failing change, let a pass cost one unit and a failure two. Give a pass the larger part of the range so a failure rules out more candidates. At full capacity the ratio of the two parts approaches the golden ratio. If both answers cost one, halve instead.

**One rounded share minimizes both the worst cost and the uniform mean at every size exactly when the two whole prices, reduced to lowest terms, sum to at most six.** This is about [exact rounding with two nonempty sides](#rounding-the-share-exact-at-the-stations-and-where-that-ends). At other prices, or when precision matters, [two rows of the capacity table](#which-cut-minimizes-both-bills) give an integer cut for both objectives. The [example](../../../examples/cost_cut.rs) compares them on the [same search](#what-it-buys).

```sh
cargo run --offline --release --example cost_cut
cargo run --offline --release --example cost_cut -- find examples/support/snapshot/field-records.txt "calibration checkpoint" 1 2
cargo run --offline --release --example cost_cut -- table 1 2 4096
```

In the [packet model](clock/packet.md) the exponents are the durations of two labels on a wire. Here they are the costs of two possible answers. A search transcript is a word of those answers; the two models therefore share a counting recurrence.

## The model

There are $n$ candidates in order and exactly one is the boundary. Every interior cut is legal. Its truthful answer keeps $k$ candidates at cost $a$ or the other $n-k$ at cost $b$. The prices are fixed positive integers with $a\le b$ and include all work repeated on each test.

Let $W(n)$ be the least worst-case total cost: $W(1)=0$ and $W(n)=\min_{1\le k<n}\max\bigl(a+W(k),\;b+W(n-k)\bigr)$.

## The optimum without searching

Define the **capacity** $C(t)=1$ for $0\le t<b$ and $C(t)=C(t-a)+C(t-b)$ for $t\ge b$. This is the generalized Fibonacci search bound of [Efraimidis, §§3–5](https://arxiv.org/abs/1012.0259).

**Theorem 1.** $W(n)\le t$ exactly when $n\le C(t)$. So $W(n)$ is the first budget whose capacity reaches $n$.

*Proof.* Induct on $t$. For $t<b$ any test may return its dear answer, which alone costs more than $t$, so only $n=1$ is settled, and $C(t)=1$. For $t\ge b$ and $n\ge 2$, $W(n)\le t$ exactly when some cut has $W(k)\le t-a$ and $W(n-k)\le t-b$. By induction that says $1\le k\le C(t-a)$ and $1\le n-k\le C(t-b)$. Such a $k$ exists exactly when $n\le C(t-a)+C(t-b)$: take $k=\min(C(t-a),\,n-1)$. $\blacksquare$

At a **full size** $n=C(t)$ the cut is forced: $k=C(t-a)$ and nothing else.

The example confirms the theorem by trying every cut of every size up to 4,096 for the four cost pairs, and in its tests for four more pairs up to 600.

**The same count as the packet.** For costs 1 and 2, $C(t)$ obeys the recurrence and the starting values of the number of label words lasting exactly $t$ ticks on the golden clock, so the two are equal. For costs 2 and 3, $C(t)$ equals the number of plastic words lasting $t+2$ ticks. At the byte frame deadlines the counts agree:

```text run=1 from="ranges settled within"
ranges settled within 13 golden and 21 plastic units of cost: 377 and 265, the word counts of the 13- and 23-tick packet frames
```

### Which cut minimizes both bills?

**At prices 1:2 and size six, filling the cheap side gives 5:1. Use 4:2 instead.** Both finish within five ticks, but even with optimal continuations the first costs 24 ticks over all six targets and the second costs 23.

For equally likely targets minimize the sum of leaf costs, the binary case of [Varn's unequal-letter-cost problem](https://scholar.afit.edu/facpub/493/). Read the leaves in order to assign the targets. Expanding a leaf whose answers so far cost $s$ replaces $s$ by $s+a$ and $s+b$, adding $s+a+b$ to the sum. Take the $n-1$ cheapest prefixes in the infinite answer tree: all their ancestors are strictly cheaper, so the choice is feasible, with ties free.

The full tree at budget $t$ expands **every** prefix costing at most $t-b$, and no others: these are exactly the places where another test fits. Its leaf count is $C(t)$ by the same recurrence. At this size the expanded set is forced for either objective. For $C(t-1)<n\le C(t)$, every mean optimum takes all the earlier prefixes and fills just enough of the ties at $t-b$. Thus it also meets the least worst-case budget $t$, and adding the $n$th leaf costs $t+a$ in the sum. The example uses this increment rather than storing the tree.

To make the cut, take $t=W(n)$. Split two candidates 1:1. Otherwise $t>b$; keep each child between its previous and current full sizes:

$$C(t-1-a)\le k\le C(t-a),\qquad C(t-1-b)\le n-k\le C(t-b).$$

These bounds are necessary and sufficient with mean-optimal continuations. At a lower endpoint the previous full subtree is forced; above it the child's least budget is exactly $t$ minus the answer price, so only its last layer is optional. The lower bounds sum to $C(t-1)$ and the upper bounds to $C(t)$. Hence `joint_cut` can always take **$k=\min(C(t-a),n-C(t-1-b))$**. At size six the dear side needs its previous two leaves, not just one.

For one query where even the budget index is too large for a table, [count affordable prefixes directly](sparse-cut.md). This returns the entire interval of joint cuts and a wide worst bill.

Replay: `cargo test --locked --offline --example cost_cut capacity`.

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

**Theorem 4.** Reduce $a:b$ by their greatest common divisor, which only rescales the bill. Round $np$ to nearest for $p=x^a$ and clamp to $[1,n-1]$ at every cut. The following are equivalent:

1. The rule attains $W(n)$ for every size.
2. It minimizes mean cost for every size under a uniform prior.
3. $a+b\le6$: the ratios are **1:1, 1:2, 1:3, 2:3, 1:4 and 1:5**.

The cutoff, uniform-mean consequence and setup example come from *When a fixed split is optimal* (independent search audit, 21 December 2026). The proof below needs only one extra root, not a complete count.

**Why full sizes decide both questions.** At $n=C(t)$ with $t\ge b$ both objectives force $k=C(t-a)$. Conversely, suppose the issued cut agrees there for every $t$. Both child sizes are nondecreasing in $n$: each increment adds one to exactly one child, including at the clamp. Thus between full sizes each count lies in the [two required intervals](#which-cut-minimizes-both-bills). Induct on $n$. Equal prices give halving with either tie direction. For $a<b$, $p$ is irrational: it solves the monic integer equation $p^b-(1-p)^a=0$ and lies strictly between zero and one.

**Why a larger sum fails.** Put $C(t)=0$ for negative indices and $d(t)=pC(t)-C(t-a)$. A discrepancy strictly below half a unit in magnitude suffices for the forced cut. Multiplying the capacity series by the recurrence polynomial gives

$$ (1-z^a-z^b)\sum_{t\ge0}d(t)z^t=(p-z^a)(1+z+\cdots+z^{a-1}). $$

When $a+b>6$, there is a root $w$ of $1-z^a-z^b$ with $x<|w|<1$. To see it, for $x\le r\le1$ form the triangle

$$r^a e^{i\alpha}+r^b e^{-i\beta}=1.$$

The lengths satisfy $|r^a-r^b|<1\le r^a+r^b$. Take the nonnegative angles continuously by the cosine rule. Both start at zero and end at $\pi/3$. Thus $b\alpha+a\beta$ reaches $2\pi$ strictly inside the interval. Pick integers $u,v$ with $av-bu=1$. Then $\theta=(\alpha+2\pi u)/a=(-\beta+2\pi v)/b$ gives $w=r e^{i\theta}$. Compare the full count in [Drungilas, Jankauskas and Junevičius, Proposition 3](https://doi.org/10.3390/math12081129).

If $d$ were bounded the series would converge at $w$, but the right side is nonzero: $|w|^a>p$ and $|w|<1$. So the discrepancy is unbounded. Both forced branches grow without bound; eventually neither is at a clamp endpoint. The rule therefore misses arbitrarily large full sizes.

**Why the six ratios work.** For unequal costs the growth term cancels from $d$ because $x^ag^t=g^{t-a}$. The remaining roots give the following bounds.

- **Costs 1 and 2.** Binet's formula gives $d(t)=(-1/\varphi)^t/\varphi$, so $|d(t)|=\varphi^{-(t+1)}\le\varphi^{-3}=0.2361$.
- **Costs 2 and 3, and 1 and 3.** The other roots are one complex pair with product $1/g$ and sum $\sigma-g$, where $\sigma$ is 0 and 1 respectively. So $d(t+2)=s\,d(t+1)-m\,d(t)$ with $s=\sigma-g$ and $m=1/g$, and the form $E(t)=d(t+1)^2-s\,d(t+1)d(t)+m\,d(t)^2$ satisfies $E(t+1)=mE(t)$ exactly. Completing the square, $d(t)^2\le E(t)/(m-s^2/4)$. From the first budget on, $|d(t)|\le\sqrt{E(3)/(m-s^2/4)}$, which is **0.4359** for the plastic pair ($d(3)=d(4)=2x^2-1$) and **0.4008** for the supergolden pair ($d(3)=2x-1$, $d(4)=3x-2$).

- **Costs 1 and 4, and 1 and 5.** Here the series is $(x-z)/(1-z-z^b)$. Each simple root $w\ne x$ contributes $B_w w^{-t}$ by partial fractions, where $B_w=(x-w)/(b-(b-1)w)$. For a conjugate pair write $q=2\Re w$, $s=|w|^2$. Then

$$|B_w|^2=\frac{x^2-xq+s}{b^2-b(b-1)q+(b-1)^2s},\qquad |1/w|=1/\sqrt{s}.$$

For **1:4** the other real root is $-y$, $y^4-y=1$. The pair has $(q,s)=(y-x,1/(xy))$ by sum and product. Bracket $x,y$ by substitution in intervals of width $10^{-7}$ starting at $0.7244919,1.2207440$ respectively. These give $|B_w|<0.255$ for all three roots, including $(x+y)/(4+3y)$ for the negative root. Thus $|d(t)|\le0.255(0.820^t+2\cdot0.941^t)<0.471$ for $t\ge5$, and $d(4)=2x-1<0.449$.

For **1:5**, $1-z-z^5=(1-z+z^2)(1-z^2-z^3)$. The pairs have $(q,s)=(1,1)$ and $(-1-x,1/x)$. With $0.7548776<x<0.7548777$ their coefficients have magnitudes below $0.198$ and $0.200$ respectively. Thus $|d(t)|\le0.396+0.400\cdot0.870^t<0.496$ for $t\ge10$. At $t=6,\ldots,9$ the capacities $3,4,5,6$ give $|d(t)|<0.471$. At $t=5$, $2x>1.5$: rounding alone would leave an empty side. **Clamping** gives the forced 1:1. $\blacksquare$

The proof rounds the **real** share. `Weights::ends` multiplies by a **represented** binary64 cut exactly; an error of $\epsilon$ in that cut still moves the product by $n\epsilon$. The demo checks through 1,000,000. For a larger range, [certify the multiplier against the legal cuts](fixed-cut.md): one integer multiply and shift handles the six ratios through `u64::MAX`, where binary64 alone gives no such guarantee. The rounding rule matters too: rounding the golden share down first costs more than the optimum at size 3, rounding up at size 5.

What if you can **refit the share** for a finite range of sizes? [One share for a whole horizon](search-horizon.md) shows how an arbitrarily small price change can defeat every share through size 21 while leaving one optimal search tree usable at each size.

For a range of fixed quotes, [how many policies suffice](price-cells.md)? The cut may depend on the remaining size even when the price needs no further refinement.

### Where does rounding first lose?

**At prices 3:4, the rounded cut first loses at 32 candidates.** A budget of 19 leaves room for $C(16)=17$ candidates after the cheap answer and $C(15)=15$ after the dear one. Even the exact share gives 18:14: $35/64<p<9/16$ by substitution in $p^4=(1-p)^3$. The worst bill rises to 20. The sum increases by one even with optimal continuations: moving a candidate saves one tick at the root but adds $W(18)-W(15)=17-15=2$ in the subtrees. Compare sizes 31 and 32 with `cargo run --locked --offline --release --example cost_cut -- table 3 4 40`.

The sweep compares the worst bill with capacity and the mean bill with the tree grown by splitting its cheapest leaf. It checks the latter construction exhaustively at small sizes. A miss in the rounding bound need not mean a loss in the search, as 1:5 shows:

```text run=1 from="every other pair of coprime" rows=0-4
every other pair of coprime costs up to 8, sizes 2..=1000000
  1:4 divides by 1.380278: worst case never above the best; mean never above the best; forced cut always within 0.4490 of the share
  3:4 divides by 1.220744: worst case above the best at 102373 sizes from 32, most 1.0000 at 32; mean above the best at 241437 sizes from 32, most 0.0312 at 32; forced cut half a unit or more from the share at 112 of 137 budgets, first budget 19 (size 32)
  1:5 divides by 1.324718: worst case never above the best; mean never above the best; forced cut half a unit or more from the share at 1 of 97 budgets, first budget 5 (size 2)
  2:5 divides by 1.236506: worst case above the best at 32356 sizes from 120, most 1.0000 at 120; mean above the best at 60559 sizes from 120, most 0.0083 at 120; forced cut half a unit or more from the share at 96 of 129 budgets, first budget 25 (size 120)
```

These are **finite binary64 measurements**. The `first budget` field checks the raw discrepancy, not the clamped cut or the decisions deeper in the tree. In the language of the [exchange note](../phase/salem/exchange.md), the remaining growth factors shrink for 1:4, include a persistent turn for 1:5 and include growth for 3:4.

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

**One search or a guarantee?** In the [field records](../../../examples/support/snapshot/field-records.txt), ask whether the first $m$ lines contain `calibration checkpoint`. A miss costs one and a match two. The rounded and integer capacity cuts tie on both aggregate bills but pay differently to find line 221.

```text run=2 from="examples/support/snapshot/field-records.txt:" rows=0-4
examples/support/snapshot/field-records.txt: 846 lines, first line containing "calibration checkpoint"; costs 1:2
  share cut: line 221 after 5 cheap and 4 dear tests, cost 13, lines requested 1996, inspected 1862; over every possible line: worst 15, mean 14.1123
  halving  : line 221 after 3 cheap and 7 dear tests, cost 17, lines requested 2556, inspected 2195; over every possible line: worst 19, mean 14.4835
  capacity : line 221 after 6 cheap and 4 dear tests, cost 14, lines requested 1946, inspected 1926; over every possible line: worst 15, mean 14.1123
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

**Setup on every probe can reverse the choice.** Try all 1,024 possible first failures once. At 1:2 the golden cut saves 536 ticks in total against halving but asks 461 more questions. Add $s$ ticks to **both** answers without changing either tree: its saving becomes $536-461s$. At five setup ticks the frozen golden rule pays 86 worst and $68{,}329/1{,}024$ on average; halving pays 70 and 65. Rebuild the capacity table at **6:7** and the worst bill falls to **68**. A one-time setup would cancel. These are model prices, not measured build times.

Replay: `cargo test --locked --offline --example cost_cut repeated_setup`.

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
- **Other whole prices.** Outside the six reduced ratios, prefer the integer cut for an all-size guarantee. A particular size can still tie.

## Can one tree survive an unknown quote?

**Use one policy up to the first size whose optimum differs across the quotes.** For a dear price in $[1.41,1.42]$ and cheap price one, a common policy is optimal through 27,991 candidates. At 27,992 the endpoints force opposite choices about one expansion. The best fixed tree still loses only $0.04$ in worst cost and $0.04/27992$ in uniform mean. A changed optimum does not by itself justify paying for a more precise quote.

The unknown ratio $R\in[L,U]$, $1\le L\le U$, is chosen once and stays fixed. The cheap side is known, every nonempty ordered split is legal, and no further quote arrives during the search. For the mean, candidates have equal prior weight. If $L=U$, use the [known-price cut](#which-cut-minimizes-both-bills). Otherwise let $p/q$ be the first Stern–Brocot mediant strictly inside $(L,U)$. Use prices $q:p$ to rank prefixes, but always bill at the actual prices.

Start with neighbors $1/1,1/0$. Replace the left neighbor if the mediant is at or below $L$, the right if it is at or above $U$; repeated steps on one side can use the largest integer multiple allowed by the same endpoint inequality. The neighboring columns have determinant of absolute value one. Any rational strictly between them has positive integer coordinates in their basis, so its numerator and denominator are each at least those of the mediant. Endpoint ties are not interior: $[1.50,1.51]$ first takes $77/51$, not $3/2$.

**First differing expansion.** Expanding a prefix of cost $s$ adds $s+1+R$ to the leaf sum. The greatest leaf cost is $R$ plus the greatest expanded prefix cost. Thus the $n-1$ cheapest prefixes minimize both bills; positivity ensures their ancestors come first.

An order reversal at a reduced ratio $P/Q$ involves cheap and dear counts differing by a nonzero multiple of $(P,-Q)$. Any interior crossing has $P\ge p$ and $Q\ge q$. At prices $q:p$ both reversed words therefore cost at least $pq$: one contains at least $p$ cheap letters and the other at least $q$ dear letters. Thus no word below $pq$ reverses order with any other word in the interval. Settle ties that hold throughout with any consistent order; ties only at an endpoint do not affect the bill.

Let $S$ be the words of cost strictly below $pq$ under $q:p$. The common policy applies through $|S|+1$ leaves. At the next size

$$H=|S|+2,\qquad |S|=\sum_{j=0}^{q-1}\binom{p-\lfloor jp/q\rfloor+j}{j+1},$$

where the sum groups by the number of dear letters and uses the [capped prefix count](sparse-cut.md#one-rank-four-offsets). Only the two pure words (one all cheap, one all dear) tie at $pq$. At $L$, precisely $S$ and the all-dear word fit under prefix price $qL$; at $U$, precisely $S$ and the all-cheap word fit under $p$. Indeed, for $(i,j)$ in $S$ the fraction $i/(q-j)<p/q$ cannot be interior by the least-pair property, so it is at most $L$. If $j>0$, $(p-i)/j>p/q$ likewise cannot be interior and is at least $U$; if $j=0$, $i<p$. Outside $S$, $j\ge q$ costs at least $qR$ with equality only for the all-dear word. For $0<j<q$, $(p-i)/j<p/q$ is at most $L$ (or nonpositive), so $i+jR\ge p$; the all-cheap case $j=0$ requires $i\ge p$. At $U>p/q$ an outside word with $j>0$ costs strictly more than $p$. Therefore at $H$ even a minimax tree must choose the indicated pure word. The cheap cut at $L$ is one plus the count of prefixes costing at most $pq-1-q$ at $q:p$, treating a negative budget as zero count. The cut at $U$ is one larger. This is the first failure of a policy for **all** sizes, not a claim that every later single size conflicts.

**Price the missing information.** Write $A=p-qL$ and $B=qU-p$. Keep $S$ and select all-cheap or all-dear: the maximum regret over $R$ in the worst bill and in the sum is respectively $A$ or $B$. At each $R$, the excess is the cost of the chosen pure word minus the cheaper of the two. The best deterministic regret is $\min(A,B)$: every tree needs at least one exterior word of either $j<q$ or $j\ge q$, incurring at least $A$ at $L$ or $B$ at $U$; its other $|S|$ words cannot cost less in total than $S$. If randomizing once before searching is allowed, choose all-cheap with probability $B/(A+B)$. This balances the endpoint regrets at $AB/(A+B)$ and the same endpoint lower bounds make it sharp. The random worst criterion is **expected tree maximum**, not the maximum over targets of their expected individual bill. For uniform mean divide the sum regrets by $H$. A perfect quote cannot save more than the corresponding robust regret at this first size. Prices for observing the quote, time to act, and any prior on $R$ still belong to the caller.

The checkout [replay](../../../examples/cost_cut/prices.rs) exhausts the tied root choices and recursively checks both subtrees on small rational endpoints. At $[1.99,2.01]$, size four forces cuts two and three; $R=2$ accepts either. At $[1.4,1.6]$ the first conflict is size eight. The large replay uses the independent budget recurrence and charges each known endpoint rather than the ranking prices:

```sh
cargo test --locked --offline --example cost_cut prices:: -- --nocapture
```

```text
ratio 17/12; size 27991 common cut 15517; size 27992 cuts [15517, 15518]
wrong pure word: worst and total regret 8/100 or 4/100
```

For context, let $z+z^R=1$: a prefix of price $i+jR$ has probability $z^{i+jR}$ for those Bernoulli letter probabilities. Cheapest expansion thus has the Tunstall ordering. [Fabris, Sgarro and Pauletti](https://doi.org/10.1109/18.556605) and [Aviran, pp. 83–85](https://escholarship.org/content/qt10k743vg/qt10k743vg.pdf) distinguish changes in expansion order from changes of the tree at a given size in coding. The result here compares two search bills and a horizon of sizes; it does not transfer a coding-rate guarantee.

## Can the quote wait?

**A common first cut buys time, not necessarily a whole search.** Suppose the cheap side is known. Its price is one and the other price $R$ is fixed but hidden in $[1.99,2.01]$. Replies are truthful and do not reveal the price, even through timing. Ask for one tree minimizing both bills at every possible price for the given size, with uniform targets and all interior cuts legal.

| Candidates | Cheap count at 1.99 | At 2.01 | With a common continuation |
| ---: | ---: | ---: | ---: |
| 4 | 2 | 3 | none |
| 5 | 3 | 3 | 3 |
| 6 | 3 or 4 | 4 | none |
| 8 | 5 | 5 | 5 |

At six, keep four on the cheap reply. Only that branch needs the quote: the other has two candidates and a forced cut. At eight, the split gives five and three, avoiding size four altogether. A failure at one size need not persist at larger sizes.

### Which trees survive both endpoints?

Let $m=n-1$ for $n>1$; a singleton stops. At each endpoint $r$ of any closed interval $1\le L\le U$, let $s_r$ be the cost of the $m$th cheapest prefix, counting the empty word and all ties with multiplicity. Take the **union** $M$ of the two sets strictly below their respective thresholds and the **intersection** $A$ of the two sets at or below. A common tree exists exactly when

$$M\subseteq A,\qquad |M|\le m\le |A|.$$

Indeed every expansion adds its prefix cost plus $1+R$ to the total. The cheapest $m$ prefixes are feasible because all ancestors are cheaper, so every mean optimum must include $M$ and stay inside $A$ to work at both ends. Conversely take $M$ and fill from $A\setminus M$ arbitrarily. Every missing choice ties at both thresholds and its ancestors are mandatory. The resulting total beats or ties every rival throughout the interval: the difference is affine in $R$. Being mean-optimal forces cheapest expansions there too, so it also minimizes the greatest internal cost plus $R$, the worst bill. This is not a test for worst cost alone.

To recover **all** compatible first cuts, start at one plus the number of mandatory prefixes beginning cheap. Of the optional words let $c$ start cheap and $d$ start dear. For $h=m-|M|$ remaining expansions add any integer from $\max(0,h-d)$ through $\min(h,c)$. At size two only the empty word expands, so return one directly. For counting, a word with $i$ cheap and $j$ dear replies costs $i+jR$ and occurs $\binom{i+j}{j}$ times. At fixed $j$ compare the two strict row lengths by maximum and the two weak lengths by minimum. Sum each row [by binomials](sparse-cut.md); removing an initial cheap letter shortens the row by one.

### When is a delayed quote worth buying?

At six, expand the empty word, $C,D,CC$ and then either $CD$ or $CCC$, writing $C,D$ for cheap and dear. Both start $4:2$. The totals are $9+7R$ and $11+6R$ respectively; take the former below two and the latter above. The endpoint minima are $22.93$ and $23.06$. Measure the largest **excess uniform mean** over knowing the price, not the largest path cost. Checking endpoints suffices: a fixed or pre-randomized total minus the minimum of affine totals is convex.

The 30 distinct six-leaf totals all have at least $0.01$ **combined** endpoint excess. Generate them from $(0,0)$ at a leaf: at cut $k$, combine child coefficient pairs $(i,j),(p,q)$ into $(i+p+k,j+q+n-k)$ for the constant and linear terms. In hundredths the endpoint excesses are integers, so the best fixed tree loses $1/600$ in mean at one end. The two trees above attain opposite excesses of exactly one hundredth. If allowed, flipping a fair coin between them before searching attains the average-endpoint lower bound $1/1200$.

An exact quote costs $d$ cheap units at entry or $4d/6$ in expectation on the four-target branch. No work is discarded; charge any restart or switching cost separately. At $d=1/500$, delaying beats the best fixed tree while buying at entry loses; the coin beats both purchases. At $d=1/1000$, only the delayed purchase beats the coin. A free passive quote needs no such trade. These comparisons do not optimize over all adaptive purchasing policies.

Replay: `cargo test --locked --offline --example cost_cut continuation::`. The [check](../../../examples/cost_cut/continuation.rs) independently minimizes both bills at each endpoint, intersects first cuts, then requires a common subtree on **both** branches. It compares the full sets against the prefix test for sizes 2 through 48 and every distinct pair among the first 40 increasing reduced fractions $p/q$ with $1\le q\le9$, $q\le p\le4q$, plus the close pair above.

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

No. `CubicStep` supplies the named station factors, `split::shares` the two shares, `Weights::ends` the nearest whole cut for the represented share, and `Partition::locate` the place that holds a given unit of probability mass. The integer fallback needs only the capacity table.
