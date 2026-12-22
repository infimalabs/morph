# Which cuts fit without a budget table?

**For one large integer quote, count the prefixes that fit instead of visiting every budget tick.** The answer is an inclusive interval of first cuts and the least worst cost. At prices $1:2$ and six candidates the interval is $[3,4]$ and the cost is five. If a host already prepared a cut at three, it need not move it to four. A cut at five also meets the deadline but raises the uniform total from 23 to 24. Check the next cut again on the surviving interval; agreement at the root does not certify an old continuation under new prices.

[`search::joint_cut(n, left_price, right_price)`](../../../src/search/cut.rs) returns left counts, not cheap counts. If the left answer costs more, reflect the cheap interval $[l,h]$ to $[n-h,n-l]$. The bill stays in the quoted units. For repeated queries at small prices the [dense capacity table](cost-cut.md#which-cut-minimizes-both-bills) reuses additions across sizes instead of repeating integer products and divisions. The table, [unknown-price policies](cost-cut.md#can-one-tree-survive-an-unknown-quote) and CLI remain checkout comparisons.

The [packaged client](../../clients/budget-caller/src/decisions.rs) keeps four of six on a left answer as prices change from $100:201$ to $100:200$ to $100:199$. Among those same four, keeping three on the next left answer is optimal at the first two quotes. At the last, only two is optimal: keeping three adds one tick to both worst cost and leaf sum. The ordered identities and truthful answer survive repricing, not the old bills. These are separate fixed-price forecasts, not a policy against future price changes. Account for obtaining the quote, planning and moving a prepared boundary separately.

## One rank, four offsets

There are $2\le n\le 2^{64}-1$ ordered candidates. Each interior cut is legal and the answer always identifies one of its two nonempty sides. A cheap answer costs $a$ and keeps $k$ candidates, the other costs $b$ and keeps $n-k$, with fixed integer $1\le a\le b\le 2^{64}-1$. For the mean, targets are equally likely. An exact hit is **not** a third answer: guessing the middle of three with a free equality outcome would change the tree. Even halving is not generally safe: at $1:2$ and eight candidates the full budget of five forces $5+3$.

Expanding a leaf of cost $x$ increases the leaf total by $x+a+b$. Thus take the $m=n-1$ cheapest prefixes, including the empty word: every ancestor is strictly cheaper. Let $s$ be the last cost taken. No set of $m$ expansions has a smaller maximum. A most expensive expanded prefix has a dear leaf child, so the least worst bill is exactly $s+b$.

Let $R(t)$ count prefixes costing at most $t$, capped at $m$, and return zero below zero. With $j$ dear letters there are $\binom{i+j}{j}$ orders of $i$ cheap and $j$ dear letters. Sum over $0\le i\le\lfloor(t-jb)/a\rfloor$ by Pascal's identity:

$$ R(t)=\min\left(m,\sum_{j=0}^{\lfloor t/b\rfloor}
\binom{\lfloor(t-jb)/a\rfloor+j+1}{j+1}\right). $$

Binary search for the first $s$ with $R(s)=m$. In each branch every prefix below $s$ is required and those exactly at $s$ are interchangeable. Removing the first letter subtracts that answer's price. Each child already has one leaf, so the cheap count must lie in

$$ \max\{1+R(s-a-1),\ m-R(s-b)\}\le k\le
\min\{1+R(s-a),\ m-R(s-b-1)\}. $$

The two intervals being intersected simply count cheap and dear expansions separately. Their lower requirements fit and their upper capacities suffice by minimality of $s$. Every integer in the intersection works with optimal subtrees: choose the required number of last ties on each side. Capping cannot remove a feasible choice since no child needs more than $m-1$ expansions. This is the same cut as the dense rule up to tie choice, not a different objective.

For coding precedents see [Kieffer on fast Tunstall generation](https://doi.org/10.1109/ISIT.2007.4557079) and [Reznik and Anisimov, Algorithm 1](https://www.reznik.org/papers/ISCTA07_VF-codes.pdf#page=6), which groups binary prefixes by length and composition and counts by binomials. Here summing one index and inverting a capped **cost** count gives a cut interval; no codebook or source probabilities are inputs.

## Where does the bound apply?

The all-cheap chain gives $m$ words through cost $(m-1)a$. All words through depth $L=\lfloor\log_2 m\rfloor$ give $2^{L+1}-1\ge m$ words through $Lb$. Use the smaller bound:

* The initial integer interval has at most $63(2^{64}-1)+1<2^{70}$ choices. Finding $s$ needs at most 70 rank comparisons, then four shifted counts. Subtract offsets only when affordable; form $a+1,b+1$ and $s+b$ in `u128`.
* Each rank has at most $L+1\le64$ terms. Each binomial top $T$ is at most $\lfloor t/a\rfloor+1\le m$ since $b\ge a$. Replace the lower index by $k=\min(j+1,T-j-1)$. Starting at one, multiply by $T-k+i$ then divide exactly by $i$ for $i=1,\ldots,k$. The intermediate coefficients $\binom{T-k+i}{i}$ are nondecreasing. Stop at the remaining count **after** division. Before any live product both factors fit `u64`, so `u128` suffices.
* These are bounds on **planning one cut**, not on probes. At $n=2^{64}-1$ and prices $1:n$, only the all-cheap chain can contribute through $s=n-2$. It forces $k=n-1$ and worst bill $2n-2$. With both prices $n$, a complete depth-64 tree lacks just one leaf relative to $2^{64}$ after collapsing one deepest sibling pair. Either side can lose that leaf: $k\in[2^{63}-1,2^{63}]$, worst bill $64n$. At size two the root alone expands, giving $k=1$ and bill $b$.

```sh
cargo test --locked --offline --example cost_cut sparse_cut
cargo test --locked --offline --example cost_cut filling_to_capacity
```

The [first test](../../../examples/cost_cut/sparse.rs) checks those extremes, refusal of empty or singleton searches and zero prices, and the complete interval in both orientations for every $1\le a\le b\le12$ and $2\le n\le128$. It compares both dense endpoints and tries every first cut against independently minimized worst and total bills. The second checks the six-candidate penalty.
