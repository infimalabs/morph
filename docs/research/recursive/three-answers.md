# Where to put two cuts when three answers have different costs

With answer costs `(2,2,3)`, a budget of two can distinguish **two** candidates if the expensive answer is impossible. It can distinguish only **one** if all three answers must be possible. That distinction changes which rounded schedules are optimal; it isn't a numerical effect.

```sh
cargo run --offline --locked --release --example three_answers -- 81
```

The [Rust example](../../../examples/three_answers.rs) puts two cuts in an ordered list. One test tells whether the boundary is before the first cut, between the cuts, or after the second. The order is part of the model: costs always appear in the order printed. The tests are truthful, and the cost depends only on the answer. A “cannot tell” that leaves overlapping candidate sets is **not** such a third answer.

## Exact oracle, with and without empty intervals

For one candidate no test is needed. Otherwise enumerate every pair of integer cuts $0\le i\le j\le n$. The child widths are $k=(i,j-i,n-j)$. Discard nonprogressing cuts, then minimize $\max_{h:k_h>0}(c_h+W(k_h))$, where $W(1)=0$. The example prints the optimum and three recursively applied rules for **each size from 1 through the supplied bound**, inclusive (default 81, maximum 255). It also plants each possible boundary at the largest solvable size in that range and looks it up by comparisons against the two ends. The worst bill must match the policy table.

There is a cheaper exact answer. Set $C(t)=0$ for negative budgets. For $t\ge0$ let $B_h=C(t-c_h)$. When the test is affordable, $C(t)=\sum_h B_h$; otherwise $C(t)=1$ (stop without testing).

| Convention | Test affordable when | Sizes searchable at budget $t$ |
|---|---|---|
| Empty interval allowed | At least two $B_h$ are positive | Every integer from 1 to $C(t)$ |
| Three nonempty intervals at every fork | All $B_h$ are positive | Every **odd** integer from 1 to $C(t)$; no even size |

**Proof.** Each possible answer must fit its own residual budget, so its capacity is an upper bound. Conversely, with empty children allowed, put one candidate in each of two affordable children and distribute any remainder up to the three capacities. This realizes all sizes from two through their sum. With three nonempty children a full ternary tree has $1+2I$ leaves after expanding $I$ internal nodes: every width in a complete search must be odd. Reserve one candidate per child, then distribute *pairs* up to their odd capacities. This realizes every odd size from three through the sum. Induction on budget proves both rows. For a feasible $n$, $W(n)$ is the first $t$ with $C(t)\ge n$. The program checks this inverse-capacity answer against cut-pair enumeration at every feasible size, not just the largest ball.

For a closed form, put $b=\max_h c_h$ and $P_r=C(r)-\sum_h C(r-c_h)$ for $0\le r<b$. From budget $b$ onward every child is affordable. Multiplying the generating series by $1-\sum_h z^{c_h}$ therefore leaves just the polynomial $\sum_{r=0}^{b-1}P_r z^r$. Expanding the reciprocal as a geometric series gives the finite coefficient formula

$$
C(t)=\sum_{r=0}^{b-1}P_r
  \sum_{\substack{k_1,k_2,k_3\ge0\\\sum_h c_h k_h=t-r}}
  \frac{(k_1+k_2+k_3)!}{k_1!\,k_2!\,k_3!}.
$$

The numerator carries the stopping convention; the denominator counts words in three **labeled** answers, even when costs coincide. For `(1,1,1)` this reduces to $3^t$ in both conventions, but the strict tree still cannot realize an even leaf count. The executable uses the equivalent integer recurrence rather than evaluating factorials.

## Three ways to allocate the widths

For costs $c_h$, take $x\in(0,1)$ such that $\sum_h x^{c_h}=1$ and use weights $p_h=x^{c_h}$. There is exactly one solution by monotonicity. These weights equalize the logarithmic reduction per unit of answer cost: $-\log p_h/c_h=-\log x$. That continuous criterion by itself says nothing about which integer cuts fit the budget.

1. **Ends:** use `Weights::ends` on the three weights and difference the rounded cumulative ends. Their widths always sum to the budget. **Thirds** uses the identical rule with three equal weights.
2. **Separate widths:** round each quota independently to nearest/even. This need not give a tree: at size 4 the `(2,2,3)` quotas round to `(2,2,1)`, totaling five. The program counts such failures before repairing them. To compare costs, add a missing unit to the most underallocated child, or remove an extra unit from the most overallocated one. This minimizes the change in total squared quota error; on ties take the first label. Three nearest-integer errors sum to an integer of magnitude at most one. This repair is a policy, not a property of `Weights`.
3. **Strict case:** an ordinary end may give zero or an even child. For odd $n\ge3$ reserve one candidate in each branch, allocate $m=(n-3)/2$ **pairs** by the chosen rule, then give child $h$ width $1+2k_h$. This compares all three policies on legal trees. At `(1,1,3)` the unadjusted ends already give `(1,2,0)` at $n=3$; at `(2,2,3)` they first fail strict feasibility at $n=5$ with `(2,2,1)`. An invalid cut is not a cheaper search.

## Does the binary half-unit argument survive?

Not unchanged. Subtracting **two** rounded ends can give a middle-width error of almost one unit. And although the two ends are nondecreasing, their difference need not be. The two outer stations have extra structure: the first two answers have equal costs. The following sufficient condition uses that symmetry, and proves an all-size result without extrapolating the executable.

Let the costs be $(a,a,b)$ in that order and the ideal shares $(p,p,1-2p)$ with $p=x^a<1/2$. **Allow empty branches.** At a full size $C=C(t)\ge2$ the capacities are $(A,A,B)$, $C=2A+B$, and the only cut that fits is exactly those widths. Write $d_t=pC-A$. If $|d_t|<1/4$ for every such budget, nearest cumulative ends are minimax for **all sizes in exact share arithmetic**.

*Proof.* At full size $R(pC)=A$ and $R(2pC)=2A$ for nearest rounding $R$. Now set $t=W(n)$, $n\le C$, $y=np$. The first width is at most $A$. The last, $n-R(2np)$, is nondecreasing in integer $n$ since $2p<1$, hence at most $B$. For the middle width $R(2y)-R(y)$, if $R(y)\ge A$ it is at most $2A-A$. Otherwise $y\le A-1/2$, and the width is at most $y+1\le A+1/2$; as an integer it is at most $A$. Thus all children fit. No child can retain the whole range since every capacity is at most $C(t-1)<n$. Induct on $n$. This proof uses the order of the repeated costs; it does not assume a middle width is monotone.

- **Golden, `(2,2,3)`:** $x=1/\varphi$, $p=x^2$. Capacities start $1,1,2$ then obey $C(t)=2C(t-2)+C(t-3)$; these are the Fibonacci numbers $F_{t+1}$ since the ordinary Fibonacci recurrence implies this one. For $t\ge2$, $d_t=(-1)^{t+1}x^{t+1}$ (check $t=2,3$, then use the Fibonacci recurrence). Its largest magnitude is $x^3<1/4$.
- **Supersilver, `(1,1,3)`:** $p=x$, $2p+p^3=1$, $g=1/p$. Capacities start $1,2,4$ then obey $C(t)=2C(t-1)+C(t-3)$. In $d_t=pC(t)-C(t-1)$ the $g^t$ term cancels. The other two roots of $z^3-2z^2-1$ have sum $s=2-g$ and product $p$; thus $d_{t+2}=s d_{t+1}-p d_t$ for $t\ge1$. Put $E_t=d_{t+1}^2-sd_{t+1}d_t+pd_t^2$. Substitution gives $E_{t+1}=pE_t$; completing the square gives $d_t^2\le E_t/(p-s^2/4)$. Substitution in $2p+p^3=1$ brackets $.453<p<.454$, so $|s|<.21$. From $d_1=2p-1$, $d_2=4p-2$ we get $|d_1|<.094$, $|d_2|<.188$, $E_1<.044$. For all $t\ge2$, $d_t^2<.454\cdot.044/(.453-.21^2/4)<1/16$. This covers *every* budget, including those where the expensive answer is unavailable.

## Which strict splits minimize both bills?

At the two station misses below, the repair is to share **expansions** between the two cheap branches rather than round two ends. This keeps the same three truthful ordered answers. Under an equal prior, the minimum total leaf bill is also the minimum mean bill after division by the number of candidates.

For more labels, [which full alphabets admit a bounded correction?](full-answers.md) A missed rounding rule may have a repair; a repeated unit root can rule out **every** fixed share with bounded corrections.

Expanding a word of price $s$ in a compulsory $d$-answer tree adds $d-1$ leaves and adds $(d-1)s+\sum_i c_i$ to the total bill. The peak bill is the largest expanded word price plus $\max_i c_i$: the deepest expansion in price has no internal child. Choose the required number of cheapest words, including the root; every parent is strictly cheaper. This minimizes both bills separately and together. At a full threshold $t$ the choice is forced for either objective. Define $N(t)=1$ below zero and $N(t)=\sum_i N(t-c_i)$ for $t\ge0$; this is $C(t+\max_i c_i)$ under the strict budget convention when $t\ge0$. The three forced widths are $N(t-c_i)$. Between successive full rows, any path that increments just one child by two per new expansion and matches both endpoints allocates only ties at the next price: each child's increment is between zero and its available ties. Recursing gives the same two optima at partial rows.

At a querying size $n=2m+1$ let $y=m-1$ expansions remain after the root. If $U$ go to the cheap group, take widths

$$ (1+2\lfloor U/2\rfloor,\ 1+2\lceil U/2\rceil,\ 1+2(y-U)). $$

Increasing $y$ by one with an increment of either zero or one in $U$ increases exactly one width. At full rows the cheap widths must be equal; with cheap price $a$ the required $U_*=N(t-a)-1$ is even. It remains to match $U_*$.

- **Prices $(1,1,k)$, $k$ a positive integer.** Let $2p+p^k=1$. Take $U$ to be nearest integer to $pn-1$, clamped to $[0,y]$. It grows by zero or one per expansion since $0<2p<1$. For $k=1$, the full tree is balanced and the formula gives its required $U_*$. For $k\ge2$, put $e_t=N(t-1)-pN(t)$, equal to $1-p$ at negative $t$. Using $N(t)=2N(t-1)+N(t-k)$ and $1-p^k=2p$, the intermediate terms telescope to

  $$ e_t=-\sum_{j=1}^{k-1}p^{k-j}e_{t-j}\qquad(t\ge0). $$

  The absolute coefficient sum is $(3p-1)/(1-p)<1$, so induction starting from $1-p$ gives $|e_t|\le3p-1<1/2$ for $t\ge0$. Thus rounding $pn-1$ gives $U_*$ at every full row.
- **Prices $(2,2,3)$.** Set $x=(\sqrt5-1)/2$, $p=x^2=1-x$. Take $U=\lfloor(y+1)p\rfloor+\lfloor(y+2)p\rfloor$. It starts at zero, and the change is the difference of two floors whose arguments are $2p<1$ apart. Here

  $$ e_t=N(t-2)-pN(t)=(-1)^t(x-2x^{t+2})\qquad(t\ge0). $$

  The initial $e_t$ are $1-3p,1-3p,3-7p$ at $t=0,1,2$. The recurrence has characteristic polynomial $(z+1)(z^2-z-1)$, giving the stated expression from those initial values. Since $|e_t|<x$, at a full row both arguments $(pn-1+x)/2$ and $(pn-1+2-x)/2$ lie strictly between $U_*/2$ and $U_*/2+1$. Both floors give $U_*/2$. Nearest rounding $pn-1$ alone already misses at 17: it gives five expansions to the cheap group instead of six.

The example uses exact comparisons on its bounded inputs. In the golden formula, $\lfloor lp\rfloor=(3l-\lfloor\sqrt{5l^2}\rfloor-1)\mathbin{\mathrm{div}}2$ for positive integer $l$. For $(1,1,k)$ binary-search the integer thresholds $(2U+3)/(2n)$ using $2z+z^k\le1$. Below $1/2$, a rational $z=a/b$ has $1-2z\ge1/b$; when $2^k\ge b$ the comparison needs no integer powers. Otherwise the tested denominators are at most 510 and the powers fit in `u128`. This is not a binary64 claim. A singleton stops and an even size cannot query in the strict model.

```sh
cargo run --offline --locked --release --example three_answers -- 101
```

| Prices | Size | Direct strict split | Peak | Total |
|---|---:|---|---:|---:|
| $(2,2,3)$ | 17 | $(7,7,3)$ | 7 | 102 |
| $(1,1,3)$ | 15 | $(7,7,1)$ | 5 | 55 |
| $(1,1,6)$ | 101 | $(49,51,1)$ | 11 | 786 |

An independent ordered-cut oracle minimizes the peak and total separately over every positive odd triple; the example also plants each target and follows the actual direct cuts. The tests compare through 101 for the golden prices and $(1,1,k)$ with $k=1,\ldots,8,10,100,1000$. When the expensive answer moves to the middle, the direct cut keeps each width with its price: $(2,3,2)$ uses $(7,3,7)$ at 17. At $(1,1,100)$ and size 3, strict peak and total are 100 and 102; the optional binary split costs 2 and 5. A nonuniform prior or an unavailable answer changes the model, not the precision of the weights.

## Results and limits

Peak excess over the optimum in the release run through **81 candidates**, in cost units; `+k @ n` gives the first size attaining the peak. A zero means a tie throughout the tested range. Only odd sizes are compared in the strict case.

| Costs | Convention | Ends | Thirds | Separately rounded, repaired |
|---|---|---:|---:|---:|
| 2,2,3 | empty allowed | 0 | +3 @ 32 | 0 |
| 2,2,3 | strict | +1 @ 17 | +2 @ 37 | +1 @ 15 |
| 1,1,3 | empty allowed | 0 | +7 @ 41 | 0 |
| 1,1,3 | strict | +1 @ 15 | +5 @ 55 | +1 @ 13 |
| 1,1,1 | either | 0 | 0 | 0 |
| 1,2,3 | empty allowed | 0 | +5 @ 41 | 0 |
| 1,2,3 | strict | 0 | +4 @ 55 | 0 |

The strict golden counterexample is a **full** size: $n=17$, $t=7$, child capacities `(7,7,3)`. The end rule on seven pairs issues `(7,5,5)`; the expensive branch won't fit, and the bill is 8. At supersilver, $n=15$, $t=5$, `(7,7,1)` is forced but `(7,5,3)` is issued, costing 6. The exhaustive comparison found no earlier strict end-rule misses. In these strict runs the repaired width and end policies had different costs at 9 and 10 sizes respectively; in the permissive runs their costs agreed on this range despite different placements. At `(1,1,3)` even the first three separately rounded raw widths total only **two** at size three. Conservation and optimality are separate questions.

| Station charge | Search interpretation and status of nearest ends |
|---|---|
| −2 supersilver | Ternary `(1,1,3)` proved minimax for real shares with empty intervals allowed. Strict pair allocation first misses at 15. |
| −1 supergolden | Binary `(1,3)` proved minimax for real shares at every size. |
| 0 unity | Equal binary costs give an exactly optimal balanced cut. As a literal cubic cost equation $x^3=1$, there is only one answer: no search beyond one candidate. |
| +1 plastic | Binary `(2,3)` proved minimax for real shares at every size. |
| +2 golden | Binary `(1,2)` and permissive ternary `(2,2,3)` both proved minimax for real shares. Strict ternary pair allocation first misses at 17. |

The [binary proofs and measured horizons](cost-cut.md) use **nonempty** children. The ternary proofs here assume exact arithmetic. The printed ends, thirds and separate-width comparisons use binary64 weights; the direct strict split and capacity oracle use integer comparisons. If the costs or legality of empty answers changes, choose the matching model before picking a rule.
