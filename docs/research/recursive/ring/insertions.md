# How many directions fit together?

On the [marked ring](../renewal.md#how-many-insertion-counts-can-be-wrong), hold all old tokens fixed. In a gap of four edges the midpoint is the only place for another token. In a gap of five, sites two and three are both available, but they are neighbors. **Two choices buy only one addition.** At length five the two arrangements with gaps $(2,3)$ and $(3,2)$ are already full. The third, $(5)$, counts once, not twice.

For a geometric realization on $n\ge3$ sites take the directions $e_i-e_{i+1}$ with indices modulo $n$. Nonneighbors are perpendicular. Each compatible addition increases the selected span by one and multiplies its Gram determinant by two. A maximum here is relative to the old selection, not to arbitrary rearrangement of the ring.

## Two ways to mark one arrangement

In a gap of length $l\ge2$ let

- $a_l=\max(l-3,0)$ count individually available sites;
- $b_l=\lfloor l/2\rfloor-1$ count how many can be occupied together. Adding $b$ tokens splits the gap into $b+1$ pieces of length at least two. Taking twos and putting any remainder on the last piece attains the bound.

Distinct gaps do not interfere. For either cost $c$, give each original arrangement weight $u^J$ where $J=\sum c_l$ over its gaps. A single gap has series $B_c=\sum_{l\ge2}z^l u^{c_l}$. Cutting at the marked token gives an ordered list, hence $F_c=1/(1-B_c)$ including the empty list.

| Cost | One gap | Whole list |
| --- | --- | --- |
| Sites | $z^2+z^3/(1-uz)$ | $(1-uz)/(1-z^2-z^3-uz(1-z^2))$ |
| Compatible additions | $(z^2+z^3)/(1-uz^2)$ | $(1-uz^2)/(1-(1+u)z^2-z^3)$ |

At $u=0$ both give $1/P$ for $P=1-z^2-z^3$: only gaps two and three survive. At $u=1$ both give $(1-z)/G$ for $G=1-z-z^2$. In the second row a factor $1+z$ cancels. The difference between all and full is $z^4/(PG)$: take a list of twos and threes, the first gap of length at least four, then any list. The unit at tick four counts one **arrangement** with an opportunity, not a squared length.

**One delayed unit separates every pair of weights.** Write the sites row as $A_t=(1-tz)/D_t$ with $D_t=P-tB$ and $B=z-z^3$. Since $B-zP=z^4$,

$$A_t-A_s=\frac{(t-s)\,z^4}{D_tD_s},\qquad \partial_tA_t=\frac{z^4}{D_t^2}.$$

At $s=t=0$ the derivative is the exactly-one layer $z^4/P^2$. At $s=0$, $t=1$ the denominator $D_1$ is $G$ and the difference is the at-least-one count $z^4/(PG)$ above. Sites against capacity, with $\widetilde A_t$ the second row,

$$A_t-\widetilde A_t=\frac{t(t-1)\,z^5}{(P-tB)(P-tz^2)}.$$

The first disagreement is the five-gap, $t^2$ against $t$, and the difference vanishes at $t=0$ and at $t=1$ at every length.

**Free sites and tokens have equal totals.** Over all arrangements of one length, free interior sites and interior tokens have the same total. Fill a free site, or empty an interior token: its neighbors were at least two away on each side, so the merged gap has length at least four with that site free. Single arrangements differ. At length four the free midpoint of $(4)$ matches the token of $(2,2)$.

## Which three continuation counts fit an integral cut?

For sites at weight $t$, keep the totals $(a,b,c)$ of prefixes ending selected, one empty after a selection, or at least two empties. A third or later empty certifies one more free site, so appending a site sends
$$ (a,b,c)\longmapsto(b+c,a,b+tc). $$
Starting at $(1,0,0)$ and reading only selected endings counts the marked ring. At an arbitrary cut the next three such readings **including the current one** are $s_0=a,s_1=b+c,s_2=a+b+tc$. Thus
$$s_2-s_1-s_0=(t-1)c.$$

For integral $t\ne1$, divisibility by $t-1$ is necessary and sufficient: divide to recover $c$, then $b=s_1-c$. The index is $|t-1|$; at zero take the **negative** residual. At one the readings must obey the golden sum, and adding any multiple of $(0,1,-1)$ is invisible. The step kills that line, so even an infinite continuation cannot separate it. These are signed linear states, not a test of nonnegative realizability or a reconstruction of the original arrangement.

At a primitive cube root $\omega$, write the residual as $u+v\omega$. For $c=x+y\omega$ this gives $(u,v)=(-x-y,x-2y)$. Hence $y=-(u+v)/3$, $x=-u-y$. Exactly one congruence $u+v\equiv0\pmod3$ cuts out an index-three sublattice: $(0,0,1)$ fails, while $(1,1,1+\omega)$ recovers $(1,0,1)$. This test joins **three successive readings**, unlike the [three-bin join](residues.md) of a total and a character at **one length**. Replay `cargo test --locked --offline --example clock_packet marked_insertions`.

## At what allowance does golden growth return?

Keep arrangements with $J\le\lfloor\alpha n\rfloor$, for $\alpha\ge0$. This limit is on the **total**, not the longest gap. Growth means the limit of the $n$th root of the retained count, not its share of all arrangements.

At $r=1/\phi$, the numbers $r^l$ for $l\ge2$ sum to one. Under this gap distribution the mean length is $2+\phi$. The mean costs, obtained by differentiating the one-gap series in $u$ at $(r,1)$, are $r^4/(1-r)^2=1$ and $r^2/(1-r^2)=r$. Golden growth starts at the corresponding cost per edge:

$$\alpha_a=\frac1{2+\phi},\qquad \alpha_b=\frac1{\phi(2+\phi)}.$$

For example, at one fifth of the ring, compatible additions already give golden growth while individual sites do not. Every nonnegative sublinear allowance gives plastic growth for both. Because free sites and tokens have equal totals, $\alpha_a$ is also the token density $1/(2+\phi)$, one token per mean gap.

**Proof, including the threshold.** For $t\le0$ define $h(t)$ by $B_c(e^{-h(t)},e^t)=1$. The left side strictly decreases in $h$; $h$ ranges from $\log\rho$ in the limit $t\to-\infty$ to $\log\phi$ at zero. The weighted count $Z_n(t)=[z^n]F_c(z,e^t)$ grows as a positive constant times $e^{nh(t)}$: the positive pole is simple, and matching phases for lengths two and three excludes any other pole of the same modulus. The pole and its residue vary analytically locally, including near zero.

The weights $p_l=e^{tc_l-h(t)l}$ sum to one. Differentiating twice gives

$$h'=\frac{E_p c_l}{E_p l},\qquad h''=\frac{E_p(c_l-h'l)^2}{E_p l}>0.$$

Costs vanish at two and three but not four. Thus $h'$ increases from zero to the stated threshold. If $N_n$ counts the retained lists, then $N_n\le e^{-t\alpha n} Z_n(t)$. For a sublinear budget take fixed $t$ first, then send it to $-\infty$; the full lists with cost zero give the matching plastic lower bound.

For $\alpha>0$, the upper bound on log growth is $\min_{t\le0}(h(t)-t\alpha)$. The minimum occurs at $h'=\alpha$ below threshold and at zero otherwise. To attain it, first choose $t$ with $\beta=h'(t)<\alpha$. Among length-$n$ lists sampled proportionally to $e^{tJ}$, the mean and variance of $J$ are the first two derivatives of $\log Z_n(t)$, hence $n\beta+O(1)$ and $nh''(t)+O(1)$ by the isolated simple pole (the remaining coefficients are exponentially smaller locally). Thus a fraction tending to one has $|J/n-\beta|<\delta$ for any $0<\delta<\alpha-\beta$. Removing the weights gives log growth at least $h(t)-t(\beta-\delta)$. Send $\delta$ to zero and $t$ up to the minimizer. This also works at equality without assuming that most lists meet the exact cutoff.

Replay `cargo test --locked --offline --example clock_packet marked_insertions` for both distributions against direct subsets through length 16.

If the counter wraps, [one residue history recovers all the other bins](residues.md). Advancing the bin and advancing time have different integer costs.

## Which old arrangements could a final one have come from?

Count pairs of an old arrangement $S$ and a final one $T\supseteq S$, with old tokens fixed and weight $u^{|T|-|S|}$. Put $y=1+u$.

- **Arbitrary subsets** of individually free sites. A gap with $a_l$ free sites gives $y^{a_l}$, so this is the sites row above with $u$ replaced by $y$. At $u=1$ its denominator reverses to $x^3-2x^2-x+1$, whose roots are $1+2\cos(2\pi j/7)$: the heptagon law shifted by one, growing at $2.24698$.
- **Compatible subsets**, where $T$ also keeps tokens two apart, including $T=S$. Choose $T$ first. Each of its tokens except the mark is old or added, and its gaps form an ordered list of lengths at least two. For $n\ge2$ the series is $z^2/(1-z-yz^2)$. At $u=0$ this is golden, the original arrangements. At $u=1$ it is $z^2/((1-2z)(1+z))$, base two.
- **Relative squared volume.** Each compatible addition doubles the Gram determinant, so weighting a pair by $\det T/\det S$ is $u=2$, growing at $(1+\sqrt{13})/2$.

The first false subset is at length five: sites two and three of a five-gap are both free, but together they are neighbors. Arbitrary subsets count that pair; compatible ones do not.

**A volume reading is not a reading of old labels.** On the six-ring take $T=\{0,2,4\}$. Four old arrangements contain the mark: $\{0\}$, $\{0,2\}$, $\{0,4\}$ and $T$ itself, with relative squared volumes $4$, $2$, $2$ and $1$. Reading ratio two leaves two histories, not one. The reflection $i\mapsto-i$ fixes the mark and $T$ and swaps them, so nothing read from $T$ alone separates them. Asking whether site two was occupied before does.

Replay `cargo test --locked --offline --example clock_packet marked_extensions` against direct masks and integer Gram determinants through length 16.

## Do the extension counts determine the arrangement?

Not their extremes. On a ten-ring, gaps $(3,7)$ and $(5,5)$ both have four free sites and room for two more tokens. Their compatible extensions number $1,4,3$ and $1,4,4$ by size: free sites $5,6,7,8$ form one path with three compatible pairs, while $2,3$ and $7,8$ form two paths with four.

All the extension counts together determine the gaps, but not their order. A gap of length $l$ leaves a path of $\max(l-3,0)$ free sites, and distinct gaps do not interact. So the count polynomial $I(z)$ is a product of path independence polynomials, each satisfying $I_a=I_{a-1}+zI_{a-2}$. At $z=-q/(1+q)^2$ that recurrence has roots $1/(1+q)$ and $q/(1+q)$, and a gap contributes $(1-q^{l-1})/((1-q)(1+q)^{l-2})$, which is $1$ at $l=2,3$. With $k$ tokens on $n$ sites,

$$(1-q)^k(1+q)^{n-2k}\,I\!\left(\frac{-q}{(1+q)^2}\right)=\prod_{\text{gaps}}\left(1-q^{l-1}\right).$$

The product names the multiset. Its first term past the constant is $-m\,q^{l-1}$ for the $m$ shortest gaps, of length $l$. Divide those factors out and repeat. Two multisets first differ in this product at $q^{l-1}$ for the shortest gap whose multiplicity differs, so $(3,7)$ and $(5,5)$ part at $q^2$. Order is lost. On twelve sites $(2,2,4,4)$ and $(2,4,2,4)$ give equal counts at every size, and no turn or reflection of the ring carries one to the other.

**How small can the ambiguity be?** Compare rings up to rotation and
reflection, ignoring which token was marked. With $n,k$ given, the
first tie is on **ten sites**: $(2,2,3,3)$ and $(2,3,2,3)$, both full.
There is no other pair there. Three gaps or fewer admit every permutation
by turns and reflections. Four or more cost at least eight sites, and
one extra edge still leaves at most one exceptional gap. At ten sites
five gaps must all be twos. With four, splitting the two extra edges
between two threes gives exactly the adjacent and opposite orders above;
putting both on one gap gives only one order.

Without $k$ even the multiset can be lost. The first and only tie at
**six sites** is $(2,2,2)$ against $(3,3)$, again with $I=1$. The
`marked_extensions` replay compares every composition through twelve
sites, retaining the least gap word among its turns and reversals.

### When can counting stop?

On the ten-ring with $k=2$, four free sites leave three possibilities:
$(3,7),(4,6),(5,5)$. Three compatible pairs settle the question at once:
$(3,7)$. Four pairs leave the latter two tied until triples are counted
(one versus zero). **A reported zero is a reading.**

Given $n,k$ and a valid prefix $I_0,\ldots,I_d$, divide out the factors
above through degree $d$. This recovers exactly the multiplicities
at lengths $2,\ldots,d+1$ from the product coefficients. Conversely
these multiplicities suffice for the prefix: longer gaps have factor
one to this precision, the prefactor has constant term one and the
substitution starts with $-q$. Thus a first difference at degree $j$
in the counts survives at that very degree, multiplied by $(-1)^j$.

If $r$ gaps of total length $L$ remain, give each $d+2$ edges. The
number of possible **multisets** is the number of partitions of the
slack $s=L-r(d+2)$ into at most $r$ positive parts: pad with zeros,
then add the floor back. Every split makes a ring, in any order.
Stop exactly when $r\le1$ or $s\le1$. The empty partition covers zero
slack (necessarily so when $r=0$); otherwise for $r\ge2,s\ge2$ the
splits $(s)$ and $(s-1,1)$ already give two answers.

One token needs no counts. For $k\ge2$ the sharp worst depth is
$D=\lfloor n/2\rfloor-k$. Indeed if $r\ge2$ at depth $D$, the known
gaps cost at least two each, so $s\le n-2k-rD\le1$. If $D>0$, take
$k-2$ twos and two gaps starting at $D+1$. There are two or three
edges left over. Both splits above agree through degree $D-1$ and
differ at $D$, even when $D=1$. The three-pair answer on ten sites
stops at depth two instead of three.

Replay `cargo test --locked --offline --example clock_packet marked_` for both identities, the equal totals and the gap recovery against direct masks through length 16.

## When can the leading term be rounded?

Use the **whole leading term**, including its coefficient, not just the growth rate. At weight two the answer depends on what was counted. The site count eventually rounds correctly. For capacity and squared-volume histories the relative error still tends to zero, but the absolute error grows and alternates.

**Proof for the two costs.** Give the original arrangement weight $u^J$ as in the table, not a weight per extension. Reversing the denominators gives

$$S(x)=(x-u)(x^2-1)-1,\qquad C(x)=x^3-(1+u)x-1.$$

Both tapes begin $1,0,1,1,1+u$. Thus the three-by-three Hankel determinant $H_n=\det(c_{n+i+j})_{0\le i,j<3}$ starts at $u-1$. Shifting one column window multiplies it by the companion determinant: $1-u$ for sites, $1$ for capacity. Except at one the order really is three: no pole disappears. At one the site denominator **loses degree**; capacity instead **cancels** the root $-1$ against its numerator. Both reduce to the golden law $x^2-x-1$ with a decaying alternating correction. The initial two-by-two determinant is one.

- At zero both laws are plastic. The discriminant is $-23$ and the conjugate pair has modulus $1/\sqrt\rho$ by the product of the roots.
- For $0<u<1$ the positive root $\lambda>1$ is unique (one sign change). Neither cubic vanishes at or below $-1$: $S$ is negative there and $C$ increases to $u-1$. So any two real companions decay, even a repeated one with its factor of $n$. A complex pair has squared modulus $(1-u)/\lambda$ or $1/\lambda$, respectively.
- For $u>1$, $S$ changes sign across each of $(-1,0),(0,1),(u,\infty)$. At two its three roots are the shifted heptagon values above for $j=1,2,3$, about $2.247,0.555,-0.802$. But $C(-1)=u-1>0$ and $C(0)=-1$: one root lies below $-1$ and one between $-1$ and zero. The positive root exceeds both magnitudes since all three sum to zero. At two the roots are $2\cos(j\pi/9)$ for $j=1,5,7$ by the triple-angle formula, about $1.879,-0.347,-1.532$. So the discarded term of largest magnitude grows like $1.532^n$ and changes sign, even as its ratio to the leading term vanishes.

**Proof for histories.** Now $u$ weights each actual addition. With $\lambda_\pm=(1\pm\sqrt{5+4u})/2$, the compatible count for $n\ge2$ is

$$E_n=\frac{\lambda_+^{n-1}-\lambda_-^{n-1}}{\lambda_+-\lambda_-}.$$

It has the stated quadratic recurrence and starts $1,1$. The negative term decays for $0\le u<1$. At one the correction is $-(-1)^{n-1}/3$, bounded but never gone. Above one it grows. At two, even the four-ring fails: the mark alone can stay or gain its opposite, and the pair can stay. Their squared-volume ratios sum to $1+2+1=4$. The leading term is $2+5/\sqrt{13}$, strictly between $3$ and $3.5$.

Replay `cargo test --locked --offline --example clock_packet marked_modes`.
