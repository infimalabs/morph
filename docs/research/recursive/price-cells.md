# How many different price quotes need different search policies?

**For every `u64` size and a dear answer costing between one and two cheap answers, 861 policies suffice and fewer cannot work.** A policy is a rule for the cut at each remaining count, not a stored tree. A host need only locate the quote in a closed interval, then use integer prices to rank the cuts. **Bill the actual prices.** At a shared endpoint either neighbor works. If the price is uncertain, one policy suffices exactly when the uncertainty interval fits in one cell.

For example, $\sqrt2$ lies between $41/29$ and $58/41$, as squaring verifies. Use the [integer cut](cost-cut.md#which-cut-minimizes-both-bills) at prices $(29+41,41+58)=(70,99)$ throughout this cell. Across the 861 cells the largest cheap and dear ranking prices are respectively 123 and 176; the largest last budget index in their capacity tables is 8,231. That is a storage bound for one table at a time, not a measured speedup or a bill at the real quote.

## Why these boundaries are exact

Fix the known cheap side and the price ratio $R\ge1$ throughout a truthful ordered search. Every nonempty binary split is legal. Require both least worst cost and least uniform mean for **every** size through $X$. This is stronger than [starting from one known size](cost-cut.md#can-the-quote-wait), and unlike [changing the quote after each reply](cost-cut.md#can-the-price-change-after-every-answer).

A prefix with $i$ cheap and $j$ dear letters has price $i+jR$. Expand the $n-1$ cheapest prefixes including the empty one: all ancestors are cheaper, each expansion adds its price plus $1+R$ to the leaf sum, and the largest expanded price plus $R$ gives the worst bill. This is also Tunstall order: with $z+z^R=1$ the word mass is $z^{i+jR}$. The [unknown-quote comparison](cost-cut.md#can-one-tree-survive-an-unknown-quote) cites Fabris–Sgarro–Pauletti and Aviran on when the expansion order or the resulting code tree changes. See Kieffer and Reznik–Anisimov for generation and counting in the [sparse calculation](sparse-cut.md). The menu here distinguishes search policies across sizes, not just trees at the last size.

A change in order first requires equality between different count pairs. At reduced $R=p/q>1$, the differences are multiples of $(p,-q)$. The earliest such tie is between $p$ cheap and $q$ dear answers, with exactly these two words on the line $qi+pj=pq$. Put a mark at $p/q$ if it is strictly inside the requested range and

$$H(p,q)=2+\sum_{j=0}^{q-1}\binom{p-\lfloor jp/q\rfloor+j}{j+1}\le X.$$

Indeed $K=H-2$ counts the words strictly below that line. For fixed $j$ sum $\binom{i+j}{j}$ over $0\le i<p-\lfloor jp/q\rfloor$. At size $H$, with $K+1$ expansions, sufficiently near the mark the last expansion must switch from the pure dear word on the left to the pure cheap word on the right. The forced cheap count increases by one. The comparison is finite: only words through depth $X-2$ can be among the first $X-1$.

Below $H$ the tie cannot affect the selected set. Hence within an unmarked open interval the same prefix order up to irrelevant ties gives the same optimal cuts, with any consistent choice among words of identical counts. Recurse by remaining size. Continuity of each tree's leaf sum gives both endpoints too, since a mean optimum uses cheapest expansions and thus also minimizes the worst bill. Conversely a policy good at any two ratios works between them: subtract any rival's affine sum at each size. It cannot skip over a mark. This proves minimality: **one plus the number of interior marks**, even though adjacent cells overlap at their boundary. A singleton quote needs just one rule.

For rational ends $a/b<c/d$ choose their mediant $(a+c)/(b+d)$ to rank the cell. To test an arbitrary interval without generating the menu, start with neighbors $1/1,1/0$. Replace the lower neighbor when the mediant is at or below the left endpoint and the upper when at or above the right. Stop strictly inside. The determinant stays a unit, so every interior numerator-denominator pair is a positive integer combination of the neighbors. The mediant is coordinatewise least; the walk terminates since until then the sum of coefficients of any fixed interior rational decreases. Its strict triangle $i/p+j/q<1$ nests inside every competing one, so its $H$ is the first conflict.

For $[5/3,2]$ this gives $H(7,4)=55$: no finer quote is needed through 54. Yet throughout the open interval, increasing prices order words through $i+2j=5$ by that level then by increasing $i$ (the cheap price in dear units lies strictly between $1/2$ and $3/5$). The [forced rows](search-horizon.md) at 16 and 21 require 9 and 13 cheap candidates. A common rounded proportion would need to be at most $19/32$ and at least $25/42$. **One policy is not one proportion.**

## Counting without building the menu

All words of length at most $q$ except the all-dear word of length $q$ are strictly below the tie, as are the $p$ pure cheap prefixes including the empty word. Thus $H\ge\max(2^{q+1},p+2)$. For $X=2^{64}-1$ only $q\le62$ contribute. For each $q$ binary search the last numerator passing the triangle test, **including unreduced pairs** for monotonicity. Intersect with the open price range, then count coprimes by whole periods of length $q$ and a remainder. The search uses the capped prefix rank at budget $pq-1$, prices $(q,p)$, cap $X-1$. Products $pq$ fit `u128`; binomial tops are at most $p$, so the live products fit as in the sparse calculation. For the separate exact check through $p=99$, there are fewer than $2^{99}$ shorter words, and even $99\cdot2^{99}$ fits.

| Price range | Cells through the last `u64` size |
| --- | ---: |
| $[1,2]$ | 861 |
| $[1,5]$ | 2,106 |
| $[1,64]$ | 8,016 |
| All $R\ge1$ | 18,446,744,079,793,555,114 |

The first cell ends at $63/62$. The full count exceeds `u64` even though the horizon fits. As $X$ grows the unbounded menu has

$$X+\sqrt{2X}+O(X^{1/3})\quad\text{cells}.$$

For $q=1$ there are $X-3$ marks. For $q=2$, odd $p$ give $H=(p^2+12p+19)/8$, hence $\sqrt{2X}+O(1)$ marks. For $q\ge3$ the last summand is at least $(p/q)^q/q!$, so $p\le q^2 X^{1/q}$. Separate $q=3$; the rest together cost $O(X^{1/4}\log^3 X)$.

## How precisely must an irrational quote be known?

For fixed irrational $R>1$ take radius $\epsilon$ small and let $p/Q$ be the least interior pair above, $H_\epsilon=H(p,Q)$. Write $h(r)>0$ for the solution of $e^{-h}+e^{-rh}=1$. Just before the tie, the $K+1$ leaves cost between $p$ and $p+p/Q$ at $r=p/Q$: each parent cost less than $p$. Their product masses sum to one. Bounding these masses at the two extremes gives

$$\log H_\epsilon=R h(R) Q+O_R(1).$$

Indeed $r h(r)$ has bounded derivative locally, and $\epsilon Q=O(1)$ by rounding $qR$ for an integer $q>1/\epsilon$ of order $1/\epsilon$.

For $\tau>0$, a uniform lower bound $\|qR\|\ge c q^{-\tau}$ on distance to the nearest integer is equivalent to $\log H_\epsilon\gtrsim_R \epsilon^{-1/(1+\tau)}$ (constants can depend on $\tau$). Forward, $cQ^{-\tau}<Q\epsilon$. Conversely take a radius just larger than the distance to the nearest $p/q$; then $Q\le q$. For badly approximable prices ($\tau=1$), pigeonholing $0,R,\ldots,MR$ modulo one gives $q\le M$ with $\|qR\|\le1/M$, hence $q\ge cM$. Taking $M$ a large enough multiple of $\epsilon^{-1/2}$ puts that fraction strictly inside, giving $H_\epsilon=\exp\Theta_R(\epsilon^{-1/2})$. At a rational center above one, sufficiently small two-sided errors instead leave a constant conflict size: only finitely many competing reduced pairs have denominator no larger nearby.

Replay: `cargo test --locked --offline --example cost_cut cells::`. The [generated checks](../../../examples/cost_cut/cells.rs) compare the count with direct enumeration on bounded ranges. At $X=128$ on $[1,6]$ they price all 25 representative policies at both ends in both orientations against exhaustive first-cut minima, and verify the forced disagreements on opposite sides of each mark.
