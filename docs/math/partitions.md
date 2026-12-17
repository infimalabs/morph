# Cuts, addresses and grants in whole units

A cut answers **who owns this rank now?** A carry answers **who is still owed service after this grant?** Rounding a fresh cut on every offer does not replace a carry. Neither operation requires irrational weights.

## Divide once: round the boundaries

For ordered nonnegative integer weights $w_0,\ldots,w_{n-1}$ of positive total $W$, let $s_i=\sum_{j<i}w_j$. At whole-unit budget $N\ge0$ set

$$E_i=R(Ns_i/W),\qquad I_i=[E_i,E_{i+1}),$$

where $R$ rounds to nearest integer, ties to even. Compare twice the division remainder with $W$ to round without a float. Monotonicity keeps widths nonnegative; telescoping gives total $E_n-E_0=N$. Each boundary is within half a unit of its ideal; each width, a difference of boundaries, is within one. Three equal weights at ten units give ends $(3,7,10)$, widths $(3,4,3)$; rounding each width independently would lose a unit. Zero weights repeat an end and own no rank.

The guarantee starts at the **input to the rounding step**. For raw integers $(3,19)$ at $N=55$, the first end is $R(7.5)=8$. Normalizing in binary64 first gives a represented cut just below $3/22$, whose exact product with 55 rounds to 7. Both conserve 55. Neither a measured length nor a rounded end identifies the weights that made it. [Weights and ties](../proofs/weights.md) · [exact integer path](../proofs/partition.md#when-the-caller-supplies-integer-weights) · [tilting a share or cut before rounding](scale.md#three-actions-of-the-same-scale).

## When does grouping hide rounding or movement?

Choose two weights of 125 and six of 129, totaling 1,024. Group the two smaller weights first and the six larger weights second. The reduced split is $125:387$, so 512 is the least positive budget that makes both group widths exact. For the eight owners, $125/1024$ is already reduced: the least exact budget is 1,024. At 512 the first two ends are 62 and 125 (62.5 rounds to even), giving widths 62 and 63, not two equal widths.

At 1,024 units compare these weights with eight equal weights, using the **same owner order** on both sides. With the smaller weights first, the seven interior ends move by $-3,-6,-5,-4,-3,-2,-1$ ranks. No two swept intervals overlap: the old ends are 128 apart and each moves by at most six. So **24 ranks change owner**, even though only six units leave the two smaller owners in total.

Put the smaller weights second and sixth in both orders, and only **eight ranks change owner**. This is the minimum: after $i$ owners the displacement is $i-4k$, where $k$ is the number of smaller weights seen, so its magnitude is at least the distance from $i$ to the nearest multiple of four. This order attains the bound at every end. Run `cargo test --locked --offline --example budgeted_view grouping` to compare the interval count with a per-rank scan of all 28 placements of the two smaller weights among the eight owners.

## What golden and plastic contribute

**Generic:** summing adjacent integer weights preserves the remaining prefix sums and total. Therefore grouping gives exactly the remaining ends, at every budget. Keep the full weights or omitted root end if a later third owner must restore exactly that cut. Merely splitting the rounded parent in the original local ratio can differ: at $N=1$, weights $(2,1,2)$ give ends $(0,1,1)$, so B owns the unit. Group A and B, then divide their one unit afresh in ratio $2:1$: A now owns it. This is a new allocation, not an inverse. The benefit of plastic here is a supplied compatible third share; the guarantee of not moving siblings works for *any* saved ends. [Preset derivation](../proofs/weights.md#default-integer-weights-golden-plastic) · [late third](../research/handbook/capacity.md#when-a-third-owner-arrives-late).

Write $u=1/\varphi$ and $t=1/\rho$. The defining equations give $u+u^2=1$ and $t^2+t^3=1$. Multiplying the latter by $t$ and $t^2$ gives $t=t^3+t^4$ and $t^2=t^4+t^5$. Thus $(u,u^2)$ is a binary split; $(t^3,t^4,t^5)$ is a ternary split with cumulative interior cuts $t^3,t$. **Specific:** the same three powers can be grouped as $(t^3,t^2)$ or $(t,t^5)$ without inventing a new ratio. The groupings carry different turns: $t+t^5=1$ is $x^5-x^4-1=(x^3-x-1)(x^2-x+1)$, a sixth turn, and $t^3+t^4+t^5=1$ is $x^5-x^2-x-1=(x^3-x-1)(x^2+1)$, a quarter turn ([ladder reading](identities/ladders.md#where-each-identity-sits-on-the-ladder)). The presets store nearest cumulative edges on a $2^{64}$ grid and difference them; the irrational cuts themselves are not machine integers.

### Can one cut show you where to put the other?

This is an experiment with exact lengths, not how the kernel chooses weights. Take three positive lengths $A,B,C$ in order. Show only $A\mid B+C$. To find the missing boundary, split $B+C$ in the proportions you see, either way round. Erase the old cut. Now $(A+B)\mid C$ must supply its own proportions for splitting $A+B$ back into $A,B$.

Up to scale and reflection there are just two rows:

| $A:B:C$ | longer to shorter at the first cut | at the second |
| --- | --- | --- |
| $\varphi:1:\varphi$ | $\varphi$ | $\varphi$ |
| $\rho^4:1:\rho$ | $\rho$ | $\rho^4$ |

Golden changes which side is longer. With plastic the same side stays longer and **the ratio changes**. In both rows the longer child faces the outside end.

You can even tell which side to open from the surviving cut. Call the long and short shares $L,S$, with $L+S=1$. **Open the short side if $L^2<S$, otherwise the long one.** The test compares $(L/S)^2$ with $1+L/S$, and $\rho<\varphi<\rho^4$. At golden equality you always open the long side. On the plastic row the left share goes from $t^2$ to $1-t^2t^3=t$, then back to $t^2$ by squaring $t$.

**Why only these?** Measure in middle pieces: $x=A/B,\ y=C/B$. The first cut asks that $x/(1+y)$ equal $y$ or $1/y$. The other asks the same with $x,y$ exchanged. Thus

$$x=y(y+1)\quad\text{or}\quad x=1+1/y,\qquad
  y=x(x+1)\quad\text{or}\quad y=1+1/x.$$

Both products would require $x>y>x$. Both reciprocal rules give $xy=y+1=x+1$, so $x=y=\varphi$. In the mixed case choose the reflection with $x=y(y+1)$ and $x(y-1)=1$. Then $y^3=y+1$, so $y=\rho$ and $x=\rho^4$. No sequence of powers was assumed.

Reversibility alone asks less. Lay the shorter length off from the opposite end and repeat: every unequal cut comes back. At $1\mid 2$ this splits the two into equals, not in the ratio $1:2$.

Even the plastic preset pieces $(t^3,t^4,t^5)$ **do not** pass the two-way test. At the cut $t\mid t^5$ the ratio is $\rho^4$, but the first two pieces have ratio $\rho$. Copying that cut into the left side puts the boundary at $t^2$ or $t^6$, never $t^3$.

### What if you start with nothing but halves?

Keep applying the rule, longer child outward. At a tie pick either side. The longer share runs

$$\tfrac12\to\tfrac34\to\tfrac9{16}\to\tfrac{193}{256}\to\cdots$$

It approaches the plastic pair $t,t^2$. In fact **every rational start does**, with exact arithmetic and both pieces positive. You need neither root to run the rule.

Above $u=1/\varphi$, opening the long side leaves shares $L^2,1-L^2$. The second is below $u$ since $1-u^2=u$. So while you stay above $u$ you square, and since $L<1$ you must leave. Precisely the starts $L=u^{1/2^k}$ for integers $k\ge0$ hit $u$ and stay golden. None is rational.

Below $u$, opening the short side gives a new long share $h=1-L(1-L)\ge3/4$. The next step gives $h^2>1/2$. This two-step map stays below $u$: since $u<5/8$, $h\le49/64$ and $h^2<3/5<u$. Its derivative $2h(2L-1)$ is less than $1/2$ in magnitude. So each pair of steps cuts the error from $t^2$ by at least half. The intervening shares tend to $t$.

**Convergence is not recovery.** An arbitrary first cut need not come back. Round after each step to the nearest eighth and even the limit changes: $5/8$ gives long share $39/64$, back to $5/8$ on that grid. [Continuing on integer counts](../research/handbook/hosts.md#which-side-must-a-child-remember).

Replay the exact cuts, the failure and the first steps from rational starts with `cargo test --locked --offline --lib ring::tests::one_cut_`.

## Locate, refine, compare

For $0\le r<N$, find the first supplied end **strictly greater** than $r$. If that is $E_{i+1}$, the address is $(i,r-E_i)$; its inverse is $E_i+o$ for $0\le o<E_{i+1}-E_i$. An empty cell has no addresses. Whole-cell admission instead counts supplied ends **at most** the budget, including repeats. Both depend on the old order, units and snapshot; a cell label alone cannot recover an offset.

To refine $[L,U)$, compute local ends at budget $U-L$ and translate them by $L$; ranks outside the parent do not change. To compare two partitions of the same ranks, merge their ordered ends. On each intervening interval both owner labels are constant. Keep intervals with different labels, coalescing adjacent intervals with the same ordered label pair. Their total length is exactly the number of ranks that must change owner to reach the new labeling; it is not bytes copied or time spent.

At ten slots let A own $[0,6)$ and B the rest. Split B in half: only $[8,10)$ goes from B to C. Global widths $(4,4,2)$ put C in the *same* place, but also hand $[4,6)$ from A to B. Two versus four changed ranks, without a special ratio. To translate an old address, recover its rank with the **old** ends, then locate it with the new ends. [Address proof](../proofs/partition.md#address-bijection-locate-rank) · [handoff comparison](../research/handbook/capacity.md#when-a-third-owner-arrives-late).

## Divide repeatedly: carry what rounding leaves

For two fixed recipients, take $D=2^{64}$, represented first share $P/D$ ($0\le P\le D$), offer $n$, and carry $0\le b<D$. Divide $b+nP=Da+b'$ with $0\le b'<D$; grant $(a,n-a)$ and keep $b'$. Starting at $b=D/2$, summing that equality gives $\sum a=\lfloor\sum nP/D+1/2\rfloor$, even for changing shares. The signed remainder $b'/D-1/2$ is the unpaid fraction in $[-1/2,1/2)$. This is **half-up on the accumulated entitlement**, not nearest-even for a single cut. Two one-unit offers at half share grant the first recipient 1 then 0; throwing the carry away and restarting would give 1 both times. The bound is relative to the represented share, not the unrounded demand.

For $n$ fixed recipients, a fixed positive total $T$ and changing widths $\sum_i w_i=T$, start balances $B_i=0$. Add $w$; serve a largest resulting balance (lowest index on ties); subtract $T$ there. Thus $B'=B+w-Te_m$, where $e_m$ selects the recipient served. Every turn preserves $\sum B_i=0$; $B_i/T$ is entitlement minus service. The largest-score rule, **not** conservation alone, gives

$$-(1-1/n)\le B_i/T\le H_n-1,\qquad H_n=\sum_{k=1}^n1/k.$$

For the upper bound induct on turns: the largest $k$ balances in share units sum to at most $k(H_n-H_k)$. If the winner is among them the debit covers their new earnings; otherwise add the winner, use the bound for $k+1$ plus one unit, then remove at least the mean. The lower bound follows because the winning pre-debit score is at least $1/n$. Mixing denominators or silently dropping an owner changes the meaning of all balances.

If a pick reserves $L>0$ units, choose using scores $B+Lw$. Its provisional change is $L(w-Te_m)$. Settle **once** at actual cost $c\ge0$ by adding $(c-L)(w-Te_m)$: the net change is $c(w-Te_m)$, including a full refund at $c=0$. That prices real spending, not elapsed time. The unit-turn bound above is not a variable-cost bound; the latter needs a cost cap and a matching reservation policy. No zero-sum check authenticates a cost or detects double settlement. Proofs: [carry](../proofs/credit/grant.md), [service](../proofs/credit/serve.md) and [settlement](../proofs/credit/settle.md).

## Can taking back a reservation improve fairness?

For **four** recipients, yes, if “fairness” means the largest absolute gap between whole units allocated and cumulative entitlement. Give out one unit per turn. Share it equally among those never served: a recipient passed over at sizes four, three and two is owed $1/4+1/3+1/2=13/12$. These shares are exact on a grid of twelfths. No irrevocable online choice avoids that worst case; [serving the most owed](../proofs/credit/serve.md) meets the bound. The target is what each recipient earned **at the shares then in force**, not today’s share of the whole past.

If all units can change owners, [largest-remainder rounding](../proofs/credit/serve.md#when-all-grants-can-be-reassigned) gives a sharp worst-case absolute error of $3/4$ on that grid. The worst case need not be the preceding history: on the **first** equal split the sole owner is already $3/4$ ahead. For **two** recipients, the same first-turn argument gives $1/2$, and [carried credit](../proofs/credit/grant.md#statement) already attains it without a takeback. These examples need no golden or plastic ratio. Nor do they say that *every* reservation must be movable to repair a particular allocation.

On identical entitlements, largest remainders minimize the worst absolute count error at each turn; they do **not** minimize moves. The [grant comparisons](../research/handbook/grants.md#many-recipients-the-limit-and-the-rule-that-meets-it) also test a different rule that rounds ordered group boundaries. Its worst **owed** figure is the largest shortfall, not necessarily the largest absolute error. Count takebacks separately: they do not measure delay or lost work. With some units already promised or spent, [can the remaining reservations meet the target, and how many must move?](../research/handbook/grants.md#can-moving-only-the-queued-grants-meet-a-target)
