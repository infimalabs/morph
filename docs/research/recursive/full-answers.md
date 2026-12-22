# When can fixed shares track every optimal cut?

A failed rounding rule does not settle this. With two answers at price 2 and one at 3, [two offset floors](three-answers.md#which-strict-splits-minimize-both-bills) repair the miss at 17 candidates. With **three** at 2 and **two** at 3, no bounded repair exists. The forced cheap width misses its limiting share by $(-1)^t(2t-1)/4$ at expansion threshold $t$.

Assume $r$ cheap labels at price $a$ and $s$ dear labels at $b>a>0$, both groups nonempty. Every deterministic query must use all $d=r+s$ answers in their given order, with any positive contiguous widths that admit complete subtrees. Write $g=d-1$. A single candidate stops. Bounded means that each label has one fixed share and its width differs from that share times $n$ by $O(1)$ candidates, uniformly in every legal querying size $n=d+gy$, $y\ge0$. Constants may depend on the alphabet.

**Classification.** For commensurate prices reduce $a:b$ to coprime integers. The table is exhaustive, whether minimizing the worst bill, the mean under a uniform target prior, or both at once.

| Multiplicities | Prices admitting bounded correction |
|---|---|
| $r>s$ | $1:b$ for every $b>1$; also $2:3$ when $(r,s)=(2,1)$ |
| $r<s$ | $1:2$ only when $s=r+1$ |
| $r=s=1$ | $a+b\le6$ |
| $r=s\ge2$ | $1:2$ or $1:3$ |

An irrational price ratio never works. Equal prices need only balance expansions among labels. These are statements about counts in exact arithmetic, not the runtime cost of computing them or a guarantee for [represented shares](fixed-cut.md).

## Which rows are compulsory?

The equal-probability coding problem goes back to [Varn](https://scholar.afit.edu/facpub/493/); compare [Abrahams on generalized Fibonacci trees](https://www.fq.math.ca/Scanned/33-1/abrahams.pdf). Here a prefix is a word of answer labels. Expanding one of price $z$ adds $g$ leaves and $gz+ra+sb$ to the total leaf bill. The peak is the greatest expanded price plus $b$: a most expensive expanded prefix has only leaf children. Taking the $(n-1)/g$ cheapest prefixes therefore minimizes both bills. All ancestors are cheaper, so the selection is legal.

Expand every prefix costing at most $t$. The leaf count is $N(t)=1$ for $t<0$ and otherwise

$$N(t)=rN(t-a)+sN(t-b).$$

At this size neither objective permits skipping any such prefix. Each cheap width must be $N(t-a)$ and each dear width $N(t-b)$. Equivalently assign lengths $x^a,x^b$ per label, with $rx^a+sx^b=1$. Cheapest words are longest intervals. For $a=1$ compare [Iacò and Ziegler’s generalized LS refinements](https://arxiv.org/abs/1503.07299) with multiplicities $L_1=r,L_b=s$ and zero between. We ask about the first split at **every** legal size, not discrepancy of a sequence of points.

Bounded error on the compulsory rows suffices. After the root, assign $U$ of the $y$ expansions to cheap labels and $y-U$ to dear ones. Divide each total evenly within its group, handing the remainder to the first labels in fixed order. A label receiving $v$ gets width $1+gv$. Interpolate $U$ linearly between successive distinct compulsory rows and round to nearest, with a fixed tie direction. The slope lies in $[0,1]$ because the new prefixes add between zero and all the new expansions to the cheap group. Each step adds exactly one expansion to one label. Thus each child stays between its two full counts and only takes available last-price ties. Recursing by child size realizes both optima. Interpolation preserves bounded error and rounding and balancing cost a bounded number of candidates. This also proves the equal-price rule, since full rows then have equal widths.

For irrational $a/b$, a price $ia+jb$ identifies the counts $(i,j)$ uniquely. Its jump has $\binom{i+j}{i}r^is^j$ prefixes; for $i+j>0$ the fraction starting cheap is $i/(i+j)$. Subtracting the bounded errors on either side forces the fixed cheap group share to approach that fraction as the jump grows. Taking $i=j$ and $j=2i$ gives incompatible limits $1/2$ and $1/3$.

## What rules out every repair?

In integer ticks put $P(z)=1-rz^a-sz^b$. Summing the recurrence with its negative-time history gives

$$ F(z)=\sum_{t\ge0}N(t)z^t=\frac{P(z)+g}{(1-z)P(z)}. $$

The singularity at 1 is removable; no zero of $P$ cancels. A cheap width minus $uN(t)$ has series $(z^a-u)F(z)+1+\cdots+z^{a-1}$. The simple positive root $x\in(0,1)$ forces $u=p=x^a$ for bounded coefficients. No other root can cancel: $z^a=x^a$ implies $z^b=x^b$, hence $z=x$ by coprimality. The dear argument is identical. Thus **$x$ must be the only interior root and every unit root must be simple**. Bounded coefficients give analyticity inside and at most $O((1-\rho)^{-1})$ radial growth at radius $\rho<1$. Conversely partial fractions then leave only bounded oscillations and decaying terms.

In the opening counterexample $P=(1-2z)(1+z)^2$. Substitution at $u=1/4$ gives the cheap error series

$$-\frac{1+3z}{4(1+z)^2}=-\frac{1}{4(1+z)}-\frac{z}{2(1+z)^2}.$$

Its coefficients give the stated alternating drift. Counting only interior roots misses the obstruction.

Here is the root count, including equality cases. Compare the Bohl method for unit coefficients in [Drungilas, Jankauskas and Junevičius, Proposition 3](https://doi.org/10.3390/math12081129).

* If $|r-s|\ge2$, the larger monomial dominates the other two terms on the circle. Rouché gives its exponent as the interior count.
* If $|r-s|=1$, write $A>B$ for the multiplicities and $h,k$ for their respective exponents. Equality in the triangle inequality requires $z^h=1,z^k=-1$. Thus only $-1$ is possible, with $h$ even and $k$ odd. Increasing $A$ by $\epsilon>0$ gives $h$ interior roots. At the boundary let $f(u)=P(-u)=1-Au^h+Bu^k$. Reject $f'(1)=0$ as multiple. Otherwise the perturbed root is at $u=1+\epsilon/f'(1)+O(\epsilon^2)$. Subtract one from $h$ only when $Bk<Ah$. Besides $h=1$, success therefore needs $h=2$. For a dear majority this means $a=1,b=2$; for a cheap majority it requires $s(b-2)<2$, giving just $s=1,b=3$.
* If $r=s=M$, increase the common coefficient $v$ from zero to $M$. The first crossing is $z=1$ at $v=1/2$. Thereafter on the circle $z^a,z^b$ must be conjugate phases with angle $\theta=\arccos(1/(2v))$. This is possible exactly when $(a+b)\theta\in2\pi\mathbb Z$: the product must be one, and raising an $(a+b)$th root to $a$ permutes those roots. All crossings are simple and inward: the real part of $(az^a+bz^b)/(z^a+z^b)$ is $(a+b)/2$, and the logarithmic derivative of the root with respect to $v$ is minus the reciprocal of that ratio on a log scale. Thus the first conjugate pair may reach the circle but must not pass it. At $M=1$ this requires $a+b\le6$, as in [binary Theorem 4](cost-cut.md#rounding-the-share-exact-at-the-stations-and-where-that-ends). For $M\ge2$, $2\pi/5<\arccos(1/4)\le\theta<\pi/2$, so $a+b\le4$.

## Can the caller skip the row table?

Use nearest rounding with halves up. The basic choice is $U=\operatorname{round}(r(pn-1)/g)$ clamped to $[0,y]$. It advances by zero or one because $0<rp<1$. At a full row the unrounded error in expansion units has magnitude $r|e_t|/g$ for $e_t=N(t-a)-pN(t)$. It suffices to hit all full rows. The constructions below also stay bounded between them: the unclamped targets are affine with slope strictly between zero and one, so clamping changes them by at most a constant, and any blocks used have fixed length.

* **Cheap majority, $a=1$.** Telescope the recurrence using $1-rp=sp^b$:

  $$ e_t=-s\sum_{j=1}^{b-1}p^{b-j}e_{t-j}. $$

  The absolute coefficient sum is $(dp-1)/(1-p)<1$ since $p<1/r$ and $d+1\le2r$. Starting at $e_t=1-p$ for $t<0$ gives $|e_t|\le dp-1<s/r$ for $t\ge0$. Hence $r|e_t|/g<s/g\le1/2$.
* **Dear majority, $s=r+1$, prices $1:2$.** Here $p=1/s$ and $e_t=-sp e_{t-1}=-e_{t-1}$. The initial magnitude $1-p<1$ suffices since $r/g=1/2$.
* **Equal groups $M\ge2$.** Every full $y$ is divisible by $M$: sum the expansions in the identical full children of each group. At $y=Mj$, round $(pn-1)/g$ for **one** cheap label, clamp to $[0,j]$, then multiply by $M$. Consecutive grid values differ by zero or $M$ since $Mp<1$. Spread that difference evenly over the $M$ unit steps. For $1:2$, $e_t=-Mp e_{t-1}$ contracts. For $1:3$, the telescoping formula gives $e_t=-A e_{t-1}-B e_{t-2}$ with $A=Mp^2,B=Mp$. Then $E_t=e_t^2+A e_t e_{t-1}+B e_{t-1}^2=B E_{t-1}$. At zero $e_0=1-2Mp\in(-1,0)$, $e_{-1}=1-p$, so $E_0<2$. Completing the square in $e_{t-1}$ gives $E_t\ge(1-A^2/(4B))e_t^2\ge15e_t^2/16$ since $B<1,p<1/2$. Thus $|e_t|\le\sqrt{32/15}<g/2$ and each full row rounds correctly.
* **Binary or the exceptional cheap pair.** Use [binary rounding](cost-cut.md#rounding-the-share-exact-at-the-stations-and-where-that-ends) or, for $(2,2,3)$, [the two offset floors and their error identity](three-answers.md#which-strict-splits-minimize-both-bills). In the latter case the floors sum to $2py+O(1)$.

## Independent checks

Run `python3 examples/full_answers.py` with normal assertions. The [integer replay](../../../examples/full_answers.py) uses no approximate roots. For $0<ru<v$, $p\ge u/v$ iff $(v-ru)^a v^{b-a}\ge s^a u^b$ by monotonicity of $rp+sp^{b/a}$. To test whether the basic choice reaches $1\le k\le y$, substitute $u=2r+g(2k-1),v=2rn$. It tests both neighbors of the forced integer.

For $1\le r,s\le8$, coprime $1\le a\le9$, $a<b\le15$ and $t=0,\ldots,49$, **412** of 3,904 tuples pass basic rounding on every row. Seven other admissible tuples need a repair on this grid: $(2,1,2,3)$ first misses at $t=4$, and $(M,M,1,3)$ for $M=3,\ldots,8$ at $t=2$. All 3,485 excluded tuples show a miss. The proof, not the sweep, excludes other bounded rules.

The replay also minimizes peak and total independently over every ordered allocation through ten expansions on examples of each construction. Making labels optional voids the comparison: at $(1,1,100)$ and three candidates, [two binary forks](three-answers.md#which-strict-splits-minimize-both-bills) beat the compulsory peak 100 and total 102 with peak 2 and total 5.
