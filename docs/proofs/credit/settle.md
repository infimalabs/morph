# Variable turn costs: `settle`

## CORE.CREDIT.SETTLE — repricing a served turn

On the post-pick `i64` vector, provide the **unscaled** [CORE.PARTITION](../partition.md) widths $w$ of total $W$, the served index $m$, and `u64` reservation $L$ and actual cost $c$. The [`settle` contract and rustdoc](../../../src/credit.rs) return success or refusal. In the orthonormal basis $e_i$ of recipient labels, write $d=\sum_i B_i e_i$ for the balances, $w=\sum_i w_i e_i$ and $u=\sum_i e_i$. A successful settlement adds to $d$ the correction $(c-L)(w-W e_m)$; its scalar product with $u$ is $(c-L)(W-W)=0$ for every admissible $W$, including refunds and cancellations. With the proper scaled pick the combined translation is exactly $c(w-W e_m)$; no reservation cost remains in the ledger. Given the full correcting record, subtract its translation for the mathematical inverse. Swapping the two arguments is **not** always a valid API inverse: a zero cost is a valid refund, but a zero reservation is refused.

Require equal lengths, a present index, $1\le LW\le$ `i64::MAX` (including a checked product), and every **final** numerator in `i64`. Otherwise leave the post-pick state unchanged; see [range without overflow](#range-without-overflow) for why exact prefix rollback suffices. A conserved sum cannot authenticate the pick, enforce a cost cap, or detect double settlement. Keep that evidence separately before using the bounds below.

## Statement

Keep a fixed roster of $n\ge1$ recipients and positive integer share total $W$. Start every balance at zero. Fix integer look-ahead $L$ and cost cap $C$, with $1\le L\le C$. Before each pick choose nonnegative integer widths $w_i$ summing to $W$, possibly using previous outcomes. Call `reserve` with the partition and $L$, take the returned turn $m$, then call [`settle`](../../../src/credit.rs) **once** on the post-pick balances with the same partition, index $m$, reservation $L$ and observed integer cost $0\le c\le C$. Cost may depend on the pick. No intervening picks, transfers or resets.

Write $p_i=w_i/W$ and $b_i=B_i/W$, with $B_i$ the balance numerator. Write $H_j=\sum_{r=1}^j 1/r$, including $H_0=0$. At every successfully settled prefix, $b_i$ equals total earned share of actual spending minus what recipient $i$ spent. Put

$$D=L(H_n-1)+(C-L)H_{n-1},\qquad A=C-L/n.$$

Then $-A\le b_i\le D$. With $L=1$ this charges one unit before the turn and settles the rest afterwards. With $L=C$ this reserves the largest turn and refunds the difference: the limits become $C(H_n-1)$ behind and $C(1-1/n)$ ahead. On grids divisible by $2,\ldots,n$, even knowing the cap cannot improve the worst-case behind limit of the latter rule: make every turn cost exactly $C$ in the [shrinking-support construction for unit turns](serve.md#the-limit-for-any-rule).

## Proof

The pick maximizes $b_i+Lp_i$. The correction adds $(c-L)(p_i-\mathbf1_{i=m})$ to the provisional lag, leaving $b'_i=b_i+c(p_i-\mathbf1_{i=m})$. Summing over turns proves the accounting identity, and summing over recipients gives zero.

**Behind.** Let $S_k$ be the sum of the largest $k$ lags. Define $g_n=0$ and $g_k=g_{k+1}+L/(k+1)+(C-L)/k$. We show $S_k\le k g_k$ simultaneously at every prefix. It holds initially. Let $K$ index the largest $k$ lags *after* the turn; write $P=\sum_{i\in K}p_i$. If $m\in K$, their sum changes by $c(P-1)\le0$; its old value was at most $S_k$.

Otherwise $k<n$. Since $m$ maximized the score and $p_m\le1-P$, summing the pick inequalities gives $\sum_K b_i+LP\le k b_m+kL(1-P)$. Substitute $b_m\le S_{k+1}-\sum_K b_i$ and add $cP$:

$$\sum_K b'_i\le\frac{k}{k+1}(S_{k+1}+L)+(c-L)P
 \le k g_{k+1}+\frac{kL}{k+1}+C-L=k g_k.$$

The last inequality holds for refunds too: $(c-L)P\le C-L$. The induction gives $S_1\le g_1=D$.

**Ahead.** Only $m$ can fall. Its provisional score was at least the mean $L/n$, hence $b'_m\ge L/n-c+(c-L)p_m$. For $c\ge L$ this is at least $L/n-C$; for $c<L$, use $p_m\le1$ to get at least $L/n-L$. This proves the lower bound.

## Range without overflow

Let $M=2^{63}-1$. For a valid history as above, two different calculations must fit:

1. **Settlement after a successful pick:** if $\lfloor WD\rfloor\le M$ and $\lfloor WA\rfloor\le M+1$, no final balance can overflow. These are the behind and ahead bounds in integer numerator units, including the asymmetric `i64::MIN`.
2. **Every pick and settlement from zero:** it suffices that $\lfloor W(D+L)\rfloor\le M$ and $\lfloor WA\rfloor\le M+1$. The first condition implies $LW\le M$, so the scaled ends exist. Each provisional score is an integer at most $\lfloor W(D+L)\rfloor$; adding a width cannot underflow. The largest score is positive (the scores sum to $LW$), so subtracting $LW$ from it fits. Apply part 1 to the resulting pick and induct. These are sufficient envelopes, not rejection tests. For a sole recipient every settled balance stays zero, regardless of cost.

`settle` computes the **net** correction $\Delta_i$ before narrowing: $(c-L)w_i$ for others, $(c-L)(w_m-W)$ for the served recipient. An admitted reservation gives $W\le M$. With arbitrary `u64` costs and `i64` balances, $|B_i+\Delta_i|\le(2^{64}-1)M+(M+1)=2^{127}-2^{64}+1$, within `i128`. Only the final `i64` can fail to fit.

Before checking entry $i$, the entries before it hold $B_j+\Delta_j$ and the rest still hold $B_j$. The corrections depend only on the supplied widths, costs and served index, not on the balances. If entry $i$ fails to narrow, subtract the same exact corrections from the written prefix. Each difference is the original `i64` $B_j$, so narrowing it is exact. Refusal restores the post-pick vector; it does **not** roll back the earlier `serve`.

**Two edges that differ.** Take $n=2,L=2$. On a grid $W$ divisible by four, give the second recipient $3W/4$ and charge its pick four units. Its lag numerator becomes $-W$. Give it the whole share: the scores tie, the first is served, and the second finishes at $(C-1)W$ when the cost is $C$. With $C=5$, the last safe settlement grid from part 1 is $2^{61}-1$; at $W=2^{61}$ the second needs $+2^{63}$ while the first fits at $-2^{63}$. With $C=7$, the last safe grid for *both* calls is $2^{60}-1$. At $W=2^{60}$ settlement fits, but giving the second the whole share again requires a pick score $8W=2^{63}$. The test exercises each last safe grid as well, using $\lfloor3W/4\rfloor$ for the first share of the second recipient.

At the first settlement failure the post-pick vector is $(-W,W)$. The corrections are $(-3W,3W)$: the first entry is temporarily written as `i64::MIN`, the second cannot be written, and the first is restored to $-W$. Both the correct result and erroneously charging the full correction have sum zero in exact arithmetic. The test checks the **unchanged vector**, not the sum.

## What it does not say

Cost is reported by the caller, not capped or authenticated by the kernel. It cannot detect stale widths, a repeated settlement or the wrong valid index. These are single-list bounds on **spent units**, not on waiting time. A transfer to remove a recipient starts a different accounting history; [the budget experiment](../../research/recursive/budget.md) measures that policy separately.

## Pinned by

Run `cargo test --locked --lib credit` to compare a repriced reservation with direct spending.

[Settlement tests](../../../src/credit/settlement_tests.rs) exhaust every reachable state for three recipients on sixths, $C=2$, both $L=1$ and $L=2$, including cost zero. They check every transition against actual earnings and spending and reach the exact numerator extrema $[-10,14]$ and $[-8,10]$. Separate witnesses test both sides of the two overflow edges, unchanged post-pick balances on refusal and a wide correction whose final balances fit.
