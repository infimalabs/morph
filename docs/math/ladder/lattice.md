# From the plastic ladder to the Leech lattice: which steps need a choice?

The [plastic delay ladder](star.md#why-three-regimes-the-lattice-the-blend-keeps) supplies a marked reflection product and its lattice; rung $n$ is $E_n$, the star $T(1,2,n-4)$. It reaches the positive $E_8$ lattice at rank eight and $II_{9,1}$ at rank ten. There are two classical ways from here to Leech.

## Add a hyperbolic plane, then choose a null line

An even unimodular integral lattice of signature $(p,q)$ requires $p-q\equiv0\pmod8$. For $p,q>0$ the signature determines its isometry class (Serre, *A Course in Arithmetic*, Ch. V). In particular, with $U$ the plane with Gram matrix $\left(\begin{smallmatrix}0&1\\1&0\end{smallmatrix}\right)$, we have $II_{8k+1,1}\cong E_8^{\oplus k}\oplus U$. The rank-ten ladder Gram matrix is symmetric integral with even diagonal, determinant $-1$ and signature $(9,1)$: this identifies the lattice, not its chosen tick.

Adding $U$ forgets which positive lattice $L$ you started with. To go back, mark a primitive null line $\mathbb Zw$ and take $w^\perp/\mathbb Zw$. In an even unimodular lattice a primitive $w$ pairs to one with some $v$; subtracting $(v^2/2)w$ makes $v$ null too. Together they split off $U$, so the quotient is the positive complement. Conversely **every** even unimodular $L$ of the indicated rank supplies such a line in $L\oplus U$. The counts below are isometry classes, not counts of vectors or clock choices (Conway–Sloane, *Sphere Packings, Lattices and Groups*, Ch. 16).

| Rank after adding $U$ | Indefinite lattice | Positive null quotients up to isometry |
|---:|---|---|
| 10 | $II_{9,1}$ | **1:** $E_8$ |
| 18 | $II_{17,1}$ | **2:** [$E_8\oplus E_8$ and $D_{16}^+$](../rank-sixteen.md#what-does-it-mean-to-share-half-a-lattice). Two $E_8$ ends [joined through two nodes](#what-crosses-when-a-reflection-chain-actually-joins-the-ends) give this lattice with $U$ exhibited. |
| 26 | $II_{25,1}$ | **24:** the Niemeier lattices, including $E_8^3$ and Leech; only Leech has no norm-two roots. Its [marked eight/sixteen cut](../leech/octad.md) needs glue. Three joined $E_8$ ends give this lattice, but their exhibited null line returns $E_8^3$. |

This is not the list of Coxeter rungs. At ranks 16 and 24 the rung determinants are $9-n=-7,-15$, not one, because the rung is [$\mathrm{II}_{9,1}\oplus A_{n-10}$](star.md#why-three-regimes-the-lattice-the-blend-keeps), and neither rung carries the full $\Phi_{30}$ clock: [that factor returns at $8,38,68,\ldots$](star.md#which-higher-rank-can-carry-the-rank-eight-clock-unchanged). Reversing the reflection order inverts the tick, keeps the reciprocal rung law and changes no entry of the table. For a marked state, [the new tip coordinate](star.md#one-rung-up-or-down-which-way-does-a-state-point) tests membership in the lower rung; for scalar observations, [a nonzero Hankel volume](../recurrences/rulers.md#the-hankel-volume) bounds visible order from below. Neither reading selects a null line.

### Two marked clocks at rank twelve

The split form $E_8\oplus U\oplus U$ has determinant $+1$ and signature $(10,2)$; it is **not** the rank-twelve Coxeter rung. Write the two hyperbolic pairs as $(\delta_i,f_i)$ with $(\delta_i,f_i)=1$. Pair against $E_8$ and both $\delta_i$ and the read has rank ten: it forgets both $\delta_i$ coordinates. The two integral ticks preserve their common null span, so this read stays rank ten in every order, including a race between the clocks.

Tick $i$ translates by an $E_8$ simple root along its plane, then sends $\delta_i$ to $\delta_i+\delta_j$ and fixes $\delta_j$; the partner coordinates receive the inverse-transpose shear. Add the $f_i$ pairing and the read has rank eleven under tick $i$ alone. If tick $j$ becomes legal, it moves $\delta_j$ into the already observed coordinate: the first such tick separates two states differing by $\delta_j$, with no new endpoint read. The closure then has rank twelve. Buying $(f_j,x)$ before that tick reconstructs the omitted coordinate exactly. Exchanging $i,j$ gives the other direction. Relative phase can change the time of the first separation and the emitted values, but not which folds preserve the promised read for every admitted step.

Run `cargo test --locked --offline --features experimental --example pump_entry rank_twelve_` for the [exact determinant, read-closure and unequal-rate schedules](../../../examples/pump_entry/salem/racing_clocks.rs). These are marked clocks chosen for the witness, not a claim that a particular rank fits a host's traffic.

### Which level-one Weyl stretches occur on three-arm stars?

[Kim, Table 1](https://arxiv.org/html/2511.11525v1#S5.T1) lists eleven reciprocal polynomials at level one in $W(E_{10})$. The table varies the group element at fixed rank; the star comparison varies the tree and takes its Coxeter element. Search the 220 sorted positive arm triples $1\le a\le b\le c\le10$, excluding the hub from each arm. A match means the **entire noncyclotomic factor** equals the printed polynomial: divide in integers and require the quotient to be one or entirely cyclotomic. The decimal radii identify rows, not matches.

| Kim row | Printed radius | Matching $(a,b,c)$ |
|---:|---:|---|
| 1 | 1.17628 | (1,2,6) |
| 2 | 1.21639 | none |
| 3 | 1.26123 | (1,2,8) |
| 4 | 1.28064 | (1,2,9), (1,3,4) |
| 5 | 1.29349 | (1,2,10) |
| 6 | 1.35098 | none |
| 7 | 1.36000 | (1,3,5) |
| 8 | 1.38364 | none |
| 9 | 1.40127 | (1,3,6), (1,4,4), (2,2,3) |
| 10 | 1.42501 | (1,3,7) |
| 11 | 1.43100 | none |

**No longer arm adds a match.** For $c\ge11$ there are three cases. The star $(1,1,c)$ is of finite type $D_{c+3}$. For $(1,2,c)$ the stretch strictly increases from row 5 at $c=10$ toward plastic, which is below $4/3$ since $(4/3)^3-4/3-1=1/27>0$. Rows 1–4 lie below $129/100$, row 5 above it, and rows 6–11 above $4/3$. Every other sorted triple contains $(1,3,11)$ or $(2,2,11)$ as a subtree. Both Coxeter polynomials are negative at $36/25$, hence both have a root above it; all eleven table roots lie below it. Enlarging a connected tree cannot decrease its adjacency spectral radius, and for a growing bipartite lap that radius is $\sqrt\lambda+1/\sqrt\lambda$, increasing in the stretch $\lambda$. The comparisons use integer evaluations: at a rational $x>1$ each monic Salem polynomial is negative below its sole expanding root and positive above.

Between the stars in rows 1 and 3 lies $T(1,2,7)$: after dividing by $x+1$ its factor is $x^{10}-x^7-x^5-x^3+1$, absent from the eleven rows. That says nothing about other levels in the Weyl group. Conversely, row 8 misses every finite three-arm star, yet its root is exactly Lehmer's number squared: for the row polynomials $P_1,P_8$, coefficient multiplication gives $P_1(x)P_1(-x)=P_8(x^2)$. A shared factor identifies a stretch, and squaring identifies a power; neither supplies an embedding or conjugacy of group actions. Replay `cargo test --locked --offline --features experimental --test point_ladder kim_level_one`.

### One register runs four ladder clocks

The native $E_{12}$ form is $E_8\oplus U\oplus A_2$, not the split form above. Use its simple-root coordinates, mapping each rung's chain to the register's chain and its branch to the register's branch. A rank-$n$ tick fires reflections on that face only, branch first, then the chain from its tip inward. On every face basis vector the masked tick equals the native $C_n$. Rank 8 reverses sign at 15 ticks and returns at 30. Rank 9 fixes $\delta$ and its 30th power shears along $\delta$. The states $\alpha_0,\alpha_0+\delta$ have the same rank-nine pairings; one rank-ten tick (ten reflections) separates them at its new tip. Rank 10 is Lehmer's law, and rank 12 is $\Phi_3$ times a reciprocal degree-ten Salem factor.

On the tape 8³ 9⁵ 10² 12⁵ 10³ 12² 9⁰ (rank$^{\text{ticks}}$), lowering rank from 12 to 10 would drop the marks $x_9=2$ and $x_{10}=1$. Refuse or keep both as residuals; selecting rank 12 again restores them. The tape matches native execution on each face, costs 203 reflections and 5 omitted-mark reads, and peaks at 12 logical words (active coordinates plus nonzero residuals). The test stores a fixed twelve-coordinate register and separate residual storage. A difference at node 9, invisible on the rank-ten face, stays off that face for the first rank-twelve tick but separates all nine rank-ten chain coordinates on the second.

On the $E_8$ face, a rank-12 tick equals the $E_8$ tick plus $h\beta$: the old tip coefficient $h$ gives the entire leakage vector in the [end-reflection handoff](star.md#one-rung-up-or-down-which-way-does-a-state-point). Subtract $h\beta$ and each event acts as $C_8$, so any staggered word of thirty rank-8 and rank-12 ticks returns. This correction keeps the tail zero; it does not preserve a live Salem clock.

Start instead with marks at zero-based nodes 6 and 8, on opposite sides of the rank-nine cut, and run $(12,8,8,12,8)$ without clearing either side. The controls advance their native clocks only on their own events. The shared $E_8$ read already differs at event 1, node 6: independent 1, shared 0. The Salem-sensitive read is one precomputed row $e_8^\mathsf{T}\Phi_3(C_{12})$: $\Phi_3$ kills the order-three component, and pulling back the row avoids two extra ticks per sample. It differs at event 2: independent 0, shared 1. Swapping the first two ticks changes the node-0 read after both events from 1 to −1. Keep the event order.

**One signed tap when the current read is blind.** Write $r=e_8^\mathsf{T}\Phi_3(C_{12})$ for the Salem read. Its backward pullback is the centered row $rC_{12}^{-1}=e_8^\mathsf{T}(C_{12}^{-1}+I+C_{12})$; pulling that row forward once and twice gives $r$ and $rC_{12}$. Evaluate any of the three on the current register. No state advances or rewinds, and no later sample is required.

With two declared candidate states and room for one extra read, buy an offered direction only if its predictions differ. A difference at mark 0 is invisible now and forward but reads $-1$ backward; a difference at mark 5 is invisible now and backward but reads $+1$ forward. Either fixed direction resolves only its own two labeled cases, with two extra reads; offering both directions resolves all four, with one extra read per case. Removing the separating offer leaves the answer unknown. A nonzero order-three residual is invisible to all three rows, so the reader buys nothing and retains both candidates. A receipt outside the declared pair also identifies neither. These are exact separation and read counts, not noise rejection or CPU timings.

Run `cargo test --locked --offline --features experimental --example pump_entry one_directional_salem_tap -- --nocapture`.

Selectable words are not a same-tick embedding. A single immutable rational tick that faithfully carries $E_8$, $E_9$ and $E_{10}$ as invariant restrictions or quotients has a minimal law divisible by all three native minimal laws: $\Phi_{30}$, $(x-1)^2(x+1)\Phi_3\Phi_5$, and Lehmer's law. The null shear forces both unity factors at rank nine. The laws are pairwise coprime, so the carrier needs degree at least $8+9+10=27$. Separately, $\Phi_{30}(C_{12})$ is invertible by Bézout, excluding a nonzero same-tick $E_8\to E_{12}$ intertwiner.

The $\Phi_{30}$ return, the $\Phi_5$ fifth clock at rank nine, and the rank-eight ten-beat packet $\Phi_3(C_8^{10})=0$ have distinct tick contracts. Positive $\sqrt\phi$ belongs to [the rank-twelve field extension](../../research/recursive/response.md), not this Coxeter register.

Run `cargo test --locked --offline --features experimental --example pump_entry salem::carrier -- --nocapture` for the [exact receipts](../../../examples/pump_entry/salem/carrier.rs).

### Return through a marked null line

The inverse operation needs a **marked primitive null line**. In the coordinate model of $II_{25,1}$, use Lorentz norm $\sum_{i=0}^{24}x_i^2-t^2$. Coordinates are either all integers or all half-integers, and $\sum x_i-t$ is even. Take $w=(0,1,\ldots,24\mid70)$. Its signed sum is 230; $\sum_{i=1}^{24}i^2=4900=70^2$ makes it null. Its pairing with $e_1-e_0$ is one, so it is primitive. [Conway and Sloane's theorem](https://neilsloane.com/doc/Me91.pdf) identifies $w^\perp/\mathbb Zw$ with Leech. Nullity alone does not: in the same lattice written as $E_8^3\oplus U$, a null generator of $U$ gives $E_8^3$ as quotient instead. The two null lines therefore cannot be related by a lattice isometry.

### How much room does a plastic clock need beside Leech?

Suppose the ambient lattice has signature $(p,q)$ and a linear isometry carries a faithfully embedded plastic triple by $T(a,b,c)=(b,c,a+b)$. Its three-dimensional span must be **totally null**: on complex eigenvectors the pairing vanishes unless the two eigenvalues multiply to one. The three distinct plastic roots have product one and none is $1$ or $-1$, so no such pair exists, even allowing repetition. Projection of a totally null space onto either definite summand is injective. Thus $p,q\ge3$ even before asking for a dual reader. Neither positive Leech nor $II_{25,1}$ works.

At **rank 24** the indefinite lattice $II_{20,4}=E_8^2\oplus U^4$ carries even the [eight exterior coordinates](../../atlas/frame.md#frameext--what-a-step-does-to-areas-and-volumes), but cannot contain a positive rank-24 lattice. If we require an isometric copy of $\Lambda$ **as well**, the sharp answers among even unimodular lattices are:

| Moving data | Required negative directions | Least rank | One attaining lattice |
|---|---:|---:|---|
| Plastic triple, with or without its dual | 3 | 30 | $\Lambda\oplus U^3=II_{27,3}$ |
| Full eight with its split form | 4 | 32 | $\Lambda\oplus U^4=II_{28,4}$ |

Indeed $p\ge24$ and $p-q$ must be a multiple of eight, **even if the subspaces overlap**. For $3\le q<8$ this forces $p\ge24+q$; for $q\ge8$ the rank is already at least 32. The latter case allows another signature at equality, $(24,8)$.

For the constructions, fix $\Lambda$ pointwise. On $U^3$ use the [paired tick](../recurrences/rulers.md#the-doubled-state-and-reader) $(u,f)\mapsto(Tu,T^{-\mathsf T}f)$, preserving $2f^\top u$ over the integers. For eight, keep the fourth pair fixed, with one basis sign reversed to write its square as $-2ab$. Mark the span $I$ of the first vector of each hyperbolic pair, choosing the $u$ side on the first three. Then $I^\perp=\Lambda\oplus I$ and $I^\perp/I=\Lambda$. The clock moves **on the discarded null directions**, not on the Leech quotient. This realizes the specified clock, not every Salem rung in one finite register.

### When does the Leech quotient lift to an invariant copy?

**Always for a third turn, not always for a quarter turn.** At rank 30 keep the same null triple $I$. In coordinates $(w,x,f)$ with square $2f^\top w+x^\top Gx$ ($G$ a Leech Gram matrix), allow the tick on $I^\perp$ to be

$$ (w,x,0)\longmapsto(Pw+Ax,Jx,0),\qquad P(a,b,c)=(b,c,a+b). $$

Here $J$ is any Leech isometry. **Every integral $A$ occurs.** After $\operatorname{diag}(P,J,P^{-\mathsf T})$ apply the shear
$$\begin{pmatrix}1&-D^\top G&C\\0&1&D\\0&0&1\end{pmatrix},
\qquad -D^\top GJ=A,\quad C+C^\top=-D^\top GD.$$
Unimodularity supplies $D$. Take the upper triangle of the symmetric right side, halving the even diagonal, for $C$. Substitution preserves the square.

An invariant section $(Hx,x,0)$ requires $PH-HJ=-A$. Write $h_i,a_i$ for the rows of $H,A$. Eliminate two:

$$h_2=h_1J-a_1,\qquad h_3=h_2J-a_2,\qquad
h_1(J^3-J-1)=b:=a_1(J^2-1)+a_2J+a_3.$$

There is one rational solution: $J$ has unit-circle spectrum and the plastic cubic has no root there. Thus the entire test is whether $b$ belongs to the integer row lattice of $J^3-J-1$. Every $b$ is possible by varying $a_3$.

* For $J^3=1$ the matrix is $-J$, a unit.
* For $J^2=-1$ the solution is $h_1=b(2J-1)/5$. There are **twelve independent residues**: modulo five the two eigenvalues $2,-2$ each occur twelve times (characteristic polynomial $(X^2+1)^{12}$), and $2J-1$ kills exactly the second space. But for **one** failed lift the cost is **index five**. Modulo integral rows, $h_2=2h_1$ and $h_3=4h_1$. The map $x\mapsto Hx\bmod I$ has just one line of values. Its kernel is the largest part of the quotient that lifts integrally to this graph, of determinant $5^2=25$. The missing residue doubles each tick.

**Waiting never repairs the lift.** The graph is exactly the subspace of orbits bounded in both time directions, even sampling every $n$th tick for any $n>0$. Indeed the outer coordinate follows $P^{-\mathsf T}$, so boundedness forces $f=0$. Then $w-Hx$ follows $P$, so it too vanishes. Conversely the graph moves by $J$. Every positive invariant lattice has bounded orbits. In the failed case even the full integral graph has determinant 25, ruling out any invariant unimodular Leech copy, not just the original coordinate section.

**Witness in the [Golay frame](../leech/octad.md#one-coordinate-convention).** On labels $\mathbb F_{23}\cup\{\infty\}$ permute by $i\mapsto-1/i$, exchanging zero and infinity. Negate the outputs at infinity and the nonzero squares. This set is the extended word of message $X^7+X^3+X$ and meets each transposed pair once, so $J^2=-1$. The permutation preserves the code (check its twelve generators). Flipping a codeword of signs preserves the common parity, adds that word to the residue bits only for odd vectors, and keeps the sum modulo eight by double evenness and self-orthogonality. With $Ax=(0,0,x_0)$ in **numerator** coordinates, $5h_1x=2x_\infty-x_0$ fails divisibility at $(4,4,0,\ldots,0)$. No multiplication on Leech is needed. Replay both turns with `cargo test --locked --features experimental --lib leech_section`.

### Where the Weyl vector becomes null

**At rank 26, after two steps of 620, one per added $E_8$.** A Weyl vector $\rho$ pairs to $-1$ with every simple root. Vinberg's algorithm, started from the controlling vector $(0,\ldots,0\mid1)$, stops with 10 simple roots for $II_{9,1}$ (the $E_{10}$ diagram) and 19 for $II_{17,1}$. Vinberg's criterion confirms that both polytopes have finite volume: every edge has exactly two ends. The Weyl vectors are $(-8,\ldots,-1,0\mid38)$ and $(-16,\ldots,-1,0\mid46)$, with norms $-1240$ and $-620$. In Conway's chamber of $II_{25,1}$ the simple roots are the lattice vectors $r$ satisfying both $r^2=2$ and $r\cdot w=-1$. The marked Weyl vector $w$ is null; the lattice form is nondegenerate.

The step is proved, not just observed at three ranks. Suppose the roots on which $\rho$ reads $-1$ contain mutually orthogonal Dynkin diagrams whose roots span the lattice. Then $\rho$ is the sum of those diagrams' Weyl vectors, and $\rho^2$ is the sum of their norms. The norms are $620=h(h+1)\cdot8/12$ for $E_8$, with Coxeter number $h=30$ (Freudenthal–de Vries), and $-1240$ for $E_{10}$. The 19 roots of $II_{17,1}$ contain $E_8\sqcup E_{10}$, so $\rho^2=620-1240$. The following Leech roots form $E_{10}\sqcup E_8\sqcup E_8$, so $w^2=620+620-1240=0$:

- the chain $e_i-e_{i+1}$, cut at $i=8$ and $i=16$;
- $-e_0-e_1$;
- $e_{22}+e_{23}+e_{24}\mid1$;
- $e_{14}+\cdots+e_{24}\mid3$;
- $(\tfrac12^{17},\tfrac32^{8}\mid\tfrac92)$.

Writing $II_{8k+1,1}=E_8^{\,k-1}\oplus E_{10}$, the norm is $620(k-3)$ for $k=1,2,3$. It is null exactly at $k=3$, where $w^\perp/\mathbb Zw$ is Leech. Nothing is claimed beyond $k=3$.

Golden enters only through $h=30$: golden's law substituted into the clock gives $\Phi_{30}=E_8$ ([the golden modes of the rank-eight clock](../golden/fold.md#golden-modes-of-the-rank-eight-clock)). Plastic enters this rank through the order-23 elements of $M_{24}$ ([which part of the Golay link is structural](../plastic/two-and-three.md#which-part-of-the-golay-link-is-structural)). Neither link is shown here to set the 620 or the null.

Replay: `cargo test --locked --offline --features experimental --test lorentzian_weyl`.

### Can a boost double the step between ideal corners?

**Yes on rays, not as an integral clock.** In $\Lambda\oplus U$ mark null $e,f$ with $(e,f)=-1$. Write $N(a)=f+a+(a,a)e/2$ and $r_a=N(a)-e$. For $a\in\Lambda$, the norm-two reflection in $r_a$ swaps $e$ with $N(a)$, so either null line gives Leech as its orthogonal quotient.

Choose perpendicular shortest $a_1,a_2,a_3$ (for instance disjoint pairs of fours in the [Golay numerator](../leech/octad.md#one-coordinate-convention)). The three $r_i=r_{a_i}$ have square two and pairwise product $-2$. The corners

$$p=(r_1+r_2)/2,\qquad q=(r_1+r_3)/2,\qquad s=(r_2+r_3)/2$$

are null, with distinct pairings $-1$. But $p=N(c)$ for $c=(a_1+a_2)/2$ of square **two**, so $c\notin\Lambda$. The primitive vector is $2p$: its $f$ coefficient is two and it cannot be halved.

**What changes at the corner?** On $(2p)^\perp$ send $Ae+x+Bf$ to $x-Bc$. Orthogonality says $A=(x,c)-B$, so this preserves squares, has kernel $\mathbb Z(2p)$ and gives the lattice

$$\{x\in\Lambda:(x,c)\in\mathbb Z\}+\mathbb Zc.$$

The first summand has index two by unimodularity and adjoining $c$ restores determinant one. This even lattice has roots. They all lie in the new coset; for any two distinct nonopposite roots both sum and difference lie in Leech, hence have square at least four. Thus they are perpendicular. The only rooted Niemeier possibility is [the $24A_1$ lattice](../leech/shell.md#what-does-plastics-law-say-about-the-vectors-the-turn-fixes) ([Shimada, Table 3.1](https://arxiv.org/html/2311.18309v1#S3.T1), opposite sign). The same argument applies at $q,s$.

**Read the boundary in integer pairs.** The square of $Ap-Br_1+Cq$ is $-2(AC-B^2)$, so the rational null rays in this span on the side $(e,V)<0$ are represented by

$$V(m,n)=m^2p-mn\,r_1+n^2q,\qquad
2V=(m-n)^2r_1+m^2r_2+n^2r_3.$$

Use coprime $m,n$, up to simultaneous sign. Reflection $S_i$ subtracts $(V,r_i)r_i$; the respective new pairs are $(-m,n),(2n-m,n),(m,2m-n)$. They preserve parity. Products allow adding any even multiple of one entry to the other. Reduce the larger absolute entry by the nearest such multiple: the maximum falls until one entry vanishes or the magnitudes agree. This leaves $p,q,s$ up to reflections. Thus $2V$ is primitive everywhere, with three reflection orbits and height $-(e,2V)=2(m^2-mn+n^2)$.

Let $D$ double $p$, halve $q$ and fix their common perpendicular, including $r_1$. This rational isometry sends the primitive $2q$ to $q$, not a lattice vector. For $T=S_2S_1$,

$$2DV(m,n)=V(2m,n),\qquad TV(m,n)=V(m+2n,n),\qquad DTD^{-1}=T^2.$$

The last identity holds on the lifts, which span the three-space, and both sides fix its perpendicular. In particular $2^kD^ks=T^{2^{k-1}}q$ for $k\ge1$. **The starting corner matters:** no word in the three reflections takes $s$ to the ray of $Ds$, since $(1,1)$ and $(2,1)$ differ modulo two. At $k=1,2,3$ the translation counts from $q$ are $1,2,4$, while the primitive heights are $6,26,114$. The denominator of $D^k(2s)$ is exactly $2^k$, since clearing it gives the primitive $2V(2^k,1)$.

### Which inputs stay integral through repeated doubling?

**Proved.** In $L=\Lambda\oplus U$ put $P=2p$, $Q=2q$, so $(P,Q)=-4$. For $k\ge1$ let $L_k$ be the inputs $X\in L$ with $D^kX\in L$. Then

$$X\in L_k\quad\Longleftrightarrow\quad
4\mid(X,Q)\quad\text{and}\quad 2^{k+2}\mid(X,P).$$

These tests already cover **every intermediate step**: the domains are nested. At one step the two divisors are 4 and 8. For example $P$ doubles forever, whereas $Q$ fails immediately: $(Q,P)=-4$ and $DQ=Q/2$.

First, the plane lattice $\mathbb ZP+\mathbb ZQ$ is primitive. Pairing with $P,Q$ puts every lattice point of their rational span in quarter coordinates. Any enlargement would therefore contain a nonzero class of order two. But the three possible halves are $p,q,r_1+s$ modulo the plane lattice, none integral by the square-two Leech obstruction above.

The components of $X$ along $P,Q$ are $-(X,Q)/4$ and $-(X,P)/4$. The boost fixes the perpendicular, so

$$D^kX-X=-\frac{(2^k-1)(X,Q)}4 P
+\frac{(2^k-1)(X,P)}{2^{k+2}} Q.$$

Primitivity requires both coefficients to be integers, and $2^k-1$ is odd. The two pairings can be prescribed independently: extend $P,Q$ to an integer basis and use unimodularity to realize its dual. Thus

$$L/L_k\cong\mathbb Z/4\oplus\mathbb Z/2^{k+2}.$$

The first step admits one class in 32; each further step halves the surviving lattice. Reversing the boost exchanges $P$ and $Q$ in the tests. In fact $D^k$ maps $L_k$ bijectively to the backward domain, not onto $L$. Forward forever requires $(X,P)=0$ and $4\mid(X,Q)$; backward forever swaps those requirements. Only the common perpendicular survives both ways forever, and there the boost is the identity.

### Can all the mirrors at one contact balance?

**Not in one sweep.** Where two Leech spheres touch externally, use every height-one mirror through that point once. Regardless of order the sweep translates by length $8\sqrt3$ in the chart with that contact at infinity. Order chooses **24 independent signs**. Two sweeps cancel exactly when every pair reverses its order, even if the second sweep does not retrace the first.

Use the [height-one roots](#can-a-boost-double-the-step-between-ideal-corners) $r_a=N(a)-e$. Since $(N(x),r_a)=1-\|x-a\|^2/2$, the mirror on the boundary is the sphere of radius $\sqrt2$ about $a$. Translate a tangent pair of centers to $0,2c$, with $c^2=2$. All mirrors through $c$ fix the primitive null vector $2N(c)$. Their offsets $a-c$ are exactly the roots of the neighbor lattice above: a contact gives $(a,c)=a^2/2\in\mathbb Z$, and conversely every root is in the new coset. The same neighbor argument uses only $2c\in\Lambda$ and $c^2=2$. Hence there are 48 offsets $\pm u_i$ on 24 perpendicular axes, $u_i^2=2$.

Invert about $c$: $y=2(x-c)/\|x-c\|^2$. The sphere at $c+s u_i$, $s=\pm1$, becomes the plane $(y,u_i)=s$. In fact the null lift

$$V(y)=e+y+(c,y)e+\tfrac12\|y\|^2 N(c)$$

is proportional to $N(x)$ for $y\ne0$, and reflection in $r_{c+s u_i}$ sends it to $V(y+(s-(y,u_i))u_i)$ by substitution. Different axes commute. Using the negative mirror then the positive adds $2u_i$; the other order subtracts it. A sequence of sweeps therefore returns every finite $y$ exactly when each axis has equally many orders of each kind. Repeating a single sweep approaches $c$ in the original chart by unbounded drift in this one, not by cancellation.

**What does the fixed ray miss?** Start at $e=V(0)$. Repeating any one order gives the same height $-(e,V(y))=\|y\|^2/2=96n^2$ after $n$ sweeps. But after two possibly different sweeps the height is $16k$ if $k$ pairs kept their order. The same second sweep can thus give zero or 384 after identical first heights. To decide return under any proposed second sweep one must distinguish all $2^{24}$ first sign patterns: choose the order cancelling one of them.

Replay the reflections before changing charts: `cargo test --locked --offline --features experimental --example salem_exchange leech_contact`.

### Which rungs can act on an even unimodular lattice?

Only rungs eight and ten *are* even unimodular. A weaker question has an exact answer: does a rung's lap (its Coxeter element), or the stretch inside it, act on **some** even unimodular lattice? Write the rung's law (characteristic polynomial) as $E_n=C_nS_n$, with $C_n$ the product of its [cyclotomic factors](star.md#which-rungs-turn-drift-or-boost-with-a-twist) and $S_n$ its Salem factor, of degree $d_n$.

**The criterion.** Let a determinant-one isometry of an even unimodular lattice of signature $(r,s)$ have characteristic polynomial $S$ with no linear factor. Then $S$ is reciprocal; the number $m$ of its roots outside the unit circle, counted with multiplicity, has $m\le r$, $m\le s$ and $m\equiv r\equiv s\pmod2$; and $|S(1)|$, $|S(-1)|$ and $(-1)^{(r+s)/2}S(1)S(-1)$ are squares. For $S$ a power of one irreducible polynomial and $r\equiv s\pmod8$ the three conditions are also sufficient. They are not sufficient in general for a product of distinct irreducible factors. For **irreducible** $S$ with $|S(1)|=|S(-1)|=1$ (the *unramified* case), the lattice can be taken to be a fractional ideal in $\mathbb Q[x]/(S)$.

**For a Salem factor** $m=1$, and $S(1)<0<S(-1)$: the real pair contributes $(1-\lambda)(1-1/\lambda)<0$ at 1, and every other pair a positive number. The third square therefore forces $d\equiv2\pmod4$, and the test is: **$|S_n(1)|$ and $|S_n(-1)|$ are squares and $d_n\equiv2\pmod4$**. The signatures are then the $(r,s)$ with $r+s=d_n$, both odd, and $r\equiv s\pmod8$. One of them is Lorentzian exactly when $d_n\equiv2\pmod8$.

**Both values follow from the rung number.** At 1 the whole law is [$9-n$](star.md#unity-reads-the-lattice-determinant). At $-1$ it is 1 on an even rung. On an odd rung it vanishes, and differentiating $(x-1)E_n=x^{n-2}F+R$ there gives $(n-1)/2$ for the law with $x+1$ removed. Divide by the values of the cyclotomic factors the rung carries:

| Factor | Carried when | Degree | At 1 | At $-1$ |
|---|---|---:|---:|---:|
| $\Phi_2$ | $n$ odd | 1 | 2 | removed |
| $\Phi_3$ | $3\mid n$ | 2 | 3 | 1 |
| $\Phi_5$ | $n\equiv4\pmod5$ | 4 | 5 | 1 |
| $\Phi_8$ | $n\equiv5\pmod8$ | 4 | 2 | 2 |
| $\Phi_{12}$ | $n\equiv6\pmod{12}$ | 4 | 1 | 1 |
| $\Phi_{18}$ | $n\equiv7\pmod{18}$ | 6 | 1 | 3 |
| $\Phi_{30}$ | $n\equiv8\pmod{30}$ | 8 | 1 | 1 |

**Verdict for $10\le n\le400$: 21 rungs pass.**

| | Rungs |
|---|---|
| Unramified | 10, 12, 14, 24 |
| Squares larger than one | 19, 33, 36, 58, 129, 130, 134, 144, 156, 178, 252, 254, 298, 370, 372, 384, 393 |

Rungs 19, 33 and 393 have $d_n=14,30,390\equiv6\pmod8$: their lattice needs at least three directions of each sign. The rest admit a Lorentzian one. Two controls show that each condition bites. Rung 11 reads $-1$ and $5$: a unit at 1 is not enough. Rung 649 reads $-64$ and $324$, both squares, in degree $644\equiv0\pmod4$: it is the first rung that fails on the sign alone. On an **even** rung the value at $-1$ is always 1 and the sign never bites. There $n-9=km^2$ with $m$ odd and $k\in\{1,3,5,15\}$ the value of $C_n$ at 1; since $m^2\equiv1\pmod8$, $n\equiv2,4,6,0\pmod8$ in turn, and removing the degrees $0,2,4,6$ of $\Phi_3$ and $\Phi_5$ leaves $d_n\equiv2\pmod4$. The other two factors an even rung can carry have degree divisible by four.

**All odd rungs, not just those in the table.** For odd $n>9$ put $a=[3\mid n]$, $b=[n\equiv4\bmod5]$, $c=[n\equiv5\bmod8]$, $e=[n\equiv7\bmod18]$, $A=3^a5^b$, $B=3^e$. The two endpoint magnitudes are squares $v^2,u^2$ exactly when
$$B u^2-A v^2=4/2^c,\qquad n=1+2^{1+c}B u^2,$$
with the four residue conditions still imposed. The degree modulo four is $n-1-2a-2e$: $\Phi_2$ removes one degree, $\Phi_3,\Phi_{18}$ remove two modulo four, and the other possible turns remove multiples of four.

Here are all solutions with square endpoints. Each row generates $u_{j+2}=2s u_{j+1}-u_j$ from the displayed pair, starting at $j=0$. Use **only** the indicated indices and set $n=1+2u_j^2>9$. The degree column decides existence; degree zero modulo four means the sign alone fails.

| $A$ | $s$ | $(u_0,u_1)$ | Keep $j$ | $d_n\bmod4$ |
| --- | --- | --- | --- | --- |
| 3 | 2 | $(2,4)$ | $j\not\equiv0\bmod3$ | 2 |
| 5 | 9 | $(2,18)$ | odd | 0 |
| 5 | 9 | $(3,47)$ | even | 2 |
| 5 | 9 | $(7,123)$ | odd | 2 |
| 15 | 4 | $(2,8)$ | all | 2 |

**Why no residue class is missing.** The flags $a,e$ cannot both be set. For $A=B=1$, factor $(u-v)(u+v)=4/2^c$: the only nonnegative solution is $(2,0)$ at $c=0$, giving the excluded rung nine. Otherwise $AB=3,5,15$. Choose $(s,t)=(2,1),(9,4),(4,1)$ respectively, so $s^2-ABt^2=1$. The integer map $(u,v)\mapsto(su+Atv,Btu+sv)$ preserves the equation. Its inverse keeps $u$ positive and strictly decreases $v$ while the new $v$ is nonnegative (use $Bu^2>Av^2$). Thus every solution descends to a seed with $0\le v^2<Bt^2(4/2^c)$; conversely each seed generates solutions. This finite square check gives:

| $(A,B)$ | Seeds $(u,v)$ for $c=0$ | Seeds for $c=1$ |
| --- | --- | --- |
| $(3,1)$ | $(2,0)$ | none |
| $(5,1)$ | $(2,0),(3,1),(7,3)$ | none |
| $(15,1)$ | $(2,0)$ | none |
| $(1,3)$ | none | $(1,1)$ |
| $(5,3)$ | none | none |

The last nonempty $c=1$ orbit cannot have $e=1$: $1+12u^2$ is $1$ or $13$ modulo 18. In all remaining rows $B=1,c=0$: $1+2u^2$ never gives $5\bmod8$ or $7\bmod18$, and $a=[3\nmid u]$, $b=[u\equiv\pm2\bmod5]$. For $A=3$, $u$ stays even and nonzero modulo three; modulo five its cycle is $2,4,4$. For $A=5$, $u$ changes sign modulo five and retains its parity; $u_{j+2}\equiv-u_j\bmod3$, so exactly one parity of indices has $3\mid u$. For $A=15$, $u$ stays even, stays nonzero modulo three, and changes sign modulo five. Substitution gives the index and degree columns above. The descent proves the unbounded result. As an independent finite check, `odd_pell_rungs` compares the recurrences to the endpoint test through one million: eight pass and only 649 fails on the sign alone.

**Three lattices built here, none cited.**

1. *The Salem part of the rung's own root lattice is glued.* The laps of the long arm's tip are a basis of the root lattice, so the lattice is $\mathbb Z[x]/(E_n)$ and the vectors killed by $S_n(C)$ are $C_n(C)$ applied to it. The Salem part plus the cyclotomic part then has index $|\operatorname{Res}(C_n,S_n)|$ in the whole lattice, the order of $\mathbb Z[x]/(C_n,S_n)$. The Gram determinant of the Salem part is $|S_n(1)|\cdot|\operatorname{Res}(C_n,S_n)|$ at every rung 11–24. At the unramified rungs 12, 14 and 24 it is **16, 121 and 53,824**. Through rung 24, the Salem part of a rung's own root lattice is unimodular only at rung ten.
2. *Rung twelve's stretch acts on rung ten's lattice.* In root coordinates with the branch leaf last, $h=\tfrac12(0,1,2,2,1,2,2,1,0,0,1,0)$ is killed by $S_{12}(C)$ and has square 2. Its first ten laps pair by the lags $2,-1,0,-1,1,0,-1,0,0,1$, with Gram determinant $-1$. They span an even unimodular lattice of signature $(9,1)$, which [is $II_{9,1}$](#add-a-hyperbolic-plane-then-choose-a-null-line). $S_{12}$ is monic, so the lap keeps that span and acts on it with law $S_{12}$. The lattice lies in the Salem subspace of rung twelve but not in its root lattice.
3. *The whole lap acts at $n=9+m^2$, $m$ odd.* Continue the affine marks down the long arm past zero: $w=(2,4,6,5,4,3,2,1,0,-1,\ldots,10-n;\,3)$. It pairs to zero with every simple root except the tip, and to $9-n$ there. So $w/m$ pairs integrally with the root lattice $L$, has square $m^2-1$, and is moved by the lap only by a vector of $L$. Then $L+\mathbb Z\,w/m$ is unimodular of signature $(n-1,1)$, the lap keeps it, and it is even exactly when $m$ is odd. Conversely the criterion needs $n-9$ to be a square on an even rung, and an odd rank carries no even unimodular lattice. So the whole law $E_n$ acts on an even unimodular lattice **exactly** at $n=10,18,34,58,90,130,\ldots$

**Opposite controls.** At rung 12 the Salem factor passes and its lattice is built, while the whole law fails: $|E_{12}(1)|=3$. At rung 18 the whole lap keeps an even unimodular lattice of index 3 over its root lattice, while its Salem factor alone cannot act on any: $S_{18}(1)=-3$. Both hold together at the irreducible rungs $9+m^2$, which are 10, 58, 130, 178, 298 and 370 through 400; there the third construction is the lattice. At the other fourteen passing rungs existence is cited, not built.

**At rung twelve the glue is two cyclic groups of order four.** There $C_{12}=\Phi_3$, and $S_{12}$ leaves $4(1+x)$ modulo $\Phi_3$, where $1+x$ is a unit. So the root lattice modulo the sum of its cyclotomic and Salem parts is $\mathbb Z[x]/(\Phi_3,4)$. Three exact readings agree. In root coordinates the twelve basis vectors of the two parts have determinant $\pm16$. Their Gram determinants give $48\cdot(-16)=(-3)\cdot16^2$. And $-x\,S_{12}+b\,\Phi_3=4$ for a whole polynomial $b$, so four times any vector splits, while the tip and its lap generate the quotient. Each part is the image of a polynomial in the lap, so the lap acts on the quotient: it multiplies by $x$, has order three and fixes only zero. Acting on the quotient is not splitting the lattice. The rational projection onto either part has [denominator four](star.md#can-two-stretches-make-a-three-lap-return), and the lattice of construction 2 enlarges the Salem part by index four: $\Phi_3(C)$ of the tip is $h-C^2h+C^6h-C^8h$.

**Rung 18 from inside its unimodular lattice.** Lattices of full rank in one rational quadratic space have determinants that differ by a square factor. The Salem part of rung 18's root lattice has determinant $-4563=-3\cdot39^2$. In the unimodular lattice of construction 3, $y=C_{18}(C)\,w/9$ is a lattice vector killed by $S_{18}(C)$. Its twelve laps pair by the lags $4,1,-3,-3,0,1,0,-1,-1,-1,-2,-4$, with determinant $-507=-3\cdot13^2$. The 3 is $|S_{18}(1)|$. So no lattice in this Salem space is unimodular, whether or not the lap keeps it, although the whole lap keeps a unimodular lattice around it. The criterion says more, for every space; this is its verdict seen in one. At rung 12 the class is $-1$, and construction 2 reaches it.

Read the degree, both values and the verdict for any rung from its rank with `star::plastic::SalemFactor::of_rank` and `acts_on_even_unimodular`; no polynomial is built. The whole lap's verdict is `star::plastic::lap_acts_on_even_unimodular`. Replay: `cargo test --locked --offline --features experimental --test unimodular_rungs`, which checks that reading against exact division for rungs 10 to 400.

**Classical, cited.** The necessary conditions, the unramified case and the failure for distinct factors are Gross and McMullen, *Automorphisms of even unimodular lattices and unramified Salem numbers* (2002). Sufficiency for a power of one irreducible polynomial is [Bayer-Fluckiger and Taelman, Theorem A](https://arxiv.org/abs/1708.05540) (2020), whose introduction states all three. Which cyclotomic factors a rung carries is [Gross, Hironaka and McMullen, Theorem 1.1](https://people.math.harvard.edu/~ctm/papers/home/text/papers/en/en.pdf). Ours is only the two values as functions of the rung number, the list, the three lattices and the two glue readings.

## What can two rank-eight inputs share at rank twelve?

Three experiments use two marked ends. They answer different questions:

| Inputs and operation | What the receiver reads | What that reading can recover |
|---|---|---|
| Two states $x,y$ in matching coordinates; take their average without a lap. | The vector $(x+y)/2$. Opposite inputs cancel even if both are nonzero. | Neither input on its own. Keeping $(x-y)/2$ as well recovers both. [Exact common and difference checks](../../../examples/pump_entry/shared_middle.rs). |
| Sender $x$, middle and receiver initially zero; run a left lap then a right lap on the same four middle coordinates. | A labelled vector. Round one reports only the sender's tip coefficient; a disconnected receiver stays zero. | The round-eight vector determines all of $x$ by an integer inverse. This is recovery after transmission, not averaging. [Relay witness](../../../examples/pump_entry/shared_middle.rs). |
| One marked right-hand root; join the ends by a reflection chain and run its two-color lap. | A scalar: the left projection's squared norm divided by the input's squared norm. With three middle nodes it is zero through lap four and **6** at lap ten. | The size of the projected response, not its sign: negating the input gives the same ratio at every lap. It is not a fraction of conserved positive energy. [Chain witness](../../../examples/pump_entry/joined.rs). |

Mark the $E_8$ subdiagram inside $E_{12}$ by the chain nodes $0,\ldots,6$ and branch node $11$. The next chain node, $7$, completes affine $E_8$. Its null root $\delta$ has coefficients $(2,4,6,5,4,3,2,1)$ on nodes $0,\ldots,7$ and $3$ on the branch. It pairs to $-1$ with $\alpha_8$ and to zero with every other simple root. The four vectors
$$\delta,\quad -(\delta+\alpha_8),\quad \alpha_9-\delta,\quad \alpha_{10}$$
are orthogonal to the marked $E_8$. The first pair has Gram matrix $U$, the second has the $A_2$ Cartan matrix, and the pairs are orthogonal. The coefficient of $\alpha_7$ in $\delta$ is one, so these four and the eight marked roots recover the original basis **over the integers**. The complement $B=U\oplus A_2$ therefore has determinant $-3$ and signature $(3,1)$, not the positive quaternion norm; this is rank twelve of the [split $E_n\cong\mathrm{II}_{9,1}\oplus A_{n-10}$](star.md#why-three-regimes-the-lattice-the-blend-keeps). The decomposition is of the lattice form, not of the tick.

Take two marked copies and match the four displayed vectors in order. Keeping the two $E_8$ blocks mutually orthogonal gives $E_8\oplus B\oplus E_8$, rank **20**: the copies share four coordinates, not eight. Exchange of the end blocks fixes the middle. Consequently any linear middle reading invariant under that exchange has the form $H(x,z,y)=D(x+y)+Lz$: linearity and exchange force the two end maps to be equal. Opposite end inputs cancel at fixed zero middle. This also holds after any number of steps of an exchange-equivariant linear evolution, since its powers still commute with exchange. It does **not** determine $D$ or ensure transfer: even $D=0$ respects exchange.

On the matched end coordinates the common and difference amplitudes are $m=(x+y)/2$ and $d=(x-y)/2$. Both are integral exactly when $x\equiv y\bmod 2E_8$. Equal inputs reproduce themselves in $m$; opposite inputs give $m=0$; a single input gives $m=d=x/2$. For that single input one copy of $m$ has one **quarter** of the input squared norm, while the duplicated common projection $(m,m)$ has **half**. Keeping both projections recovers $(x,y)=(m+d,m-d)$; the common output alone cannot. A transfer time or a replicated output from Salem dynamics requires a coupling operator and an initial or boundary condition for the shared four coordinates. Matching the quadratic forms supplies neither. [Exact marked-basis and port checks](../../../examples/pump_entry/shared_middle.rs).

### What can simultaneous writers hide from the face?

In the marked complement $U\oplus A_2$, give two writers one null
coefficient each, and a third the last simple-root reflection. The null
writers independently change $u\mapsto-u$ and $v\mapsto-v$. Each alone
changes $2uv$ when $uv\ne0$; together they preserve it for every input.
All three leave every marked $E_8$ pairing invariant. The combined map is
an integral isometry, and conjugating the native lap by it leaves the
characteristic law unchanged. None of this makes it commute with the
native lap: the next lap can expose a change to the same face.

At $(u,v)=(1,2)$ and the last $A_2$ root, three fixed signed pickups
read $(1,2,2)$ before the batch and $(-1,-2,-2)$ after it. Each pickup
distinguishes just its own writer among the eight possible batches. The
face alone cannot exclude any writer; the norm distinguishes an unmatched
null flip, not which writer flipped. The three declared writes read the
same pre-state and commute. Substituting two adjacent $A_2$ reflections
does not license a merge: on their sum the two orders give tip readings
$1$ and $-2$, with unchanged norm and face. Keep the order whenever the
promised pickup can tell.

Replay: `cargo test --locked --offline --features experimental --example pump_entry shared_middle_simultaneous_writers`.

### A relay using the shared four coordinates

Here is one transfer rule on the determinant $-3$ lattice $E_8^L\oplus B\oplus E_8^R$. Start at $(x,0,0)$. In each round run the marked $E_{12}$ Coxeter lap on **left and middle**, then on **right and the updated middle**. Each lap reflects the simple roots in descending index order and fixes the unused end. Both preserve the full signed form, so their product does too. We pass the actual four integer coordinates of $B$, not its four Gram pairings: for example, the first null basis vector has coordinates $(1,0,0,0)$ but pairings $(0,1,0,0)$.

**Two writers, three local readings.** Each end starts at simple root 0; the middle starts at $(1,-2,0,0)$. In one batch the left and right writers replace their root-0 and root-2 coefficients with $(a,h)$ and $(b,k)$. Each adds $1-x^2-y^2$ to the shared middle coefficient $v$ for its own pair $(x,y)$. Because the two simple roots are orthogonal and $u=1$, the full signed square stays zero. The native round preserves it and `undo` returns the edited state exactly. Only the coordinate writes are simultaneous; the following relay round still runs left then right.

| Edited coefficients $(a,h;b,k)$ | Left $L_7-L_0$ | Middle $v$ | Right $R_0$ |
|---|---|---|---|
| $(-1,0;-1,0)$ | detected | blind | detected |
| $(1,1;1,1)$ | blind | detected | blind |
| $(-1,1;1,1)$ | detected | detected | blind |

Each centre reads once, at commit, against its unedited reading. Together they see $(-a,-a^2-h^2-b^2-k^2,b)$: reversing either hidden sign leaves the whole observation unchanged, not the state. In the box $\{-1,0,1\}^4$ there are 81 updates and only 27 distinct readings. This identifies neither an actor nor authorisation; blindness at commit says nothing about a later tap. Replay the three rows and the exhaustive collision check with `cargo test --locked --offline --features experimental --example pump_entry shared_middle_joint_edits_at_three_centres -- --nocapture`.

The experimental Rust [`Relay`](../../../src/experimental/shared_middle.rs) stores both ends and the middle. Its `round` returns the next state; `undo` runs the right lap first, then the left, with **ascending** labels in each. Both return `None` without changing the input if a native root coordinate, an intermediate reflection, or a half-round output exceeds the signed 64-bit range. From the full state this reverses any successful round exactly, even with nonzero initial middle and receiver; the receiver-only measurements below assume both start at zero.

Each simple reflection replaces just $x_i$ by the sum of its neighbours
minus $x_i$. The neighbours have not changed, so reflecting again
restores $x_i$. Cancel the last reflection first and repeat to undo
any word. The two changes of basis in a lap are inverse too. With no
edit, undo retraces already representable values, including the middle
between laps. With a turnaround edit $d$, linearity gives
$U^{-k}(U^k x+d)-x=U^{-k}d$ for round $U$ over the integers. A partial
read $P$ distinguishes edits only if $PU^{-k}$ is injective on them.

**Widen before subtracting.** Let $a=2^{60}$ and $z$ have just right
coordinate 0 equal to $a$. Start at $U^{-1}(-z)$, take one round,
add $2z$ and undo. Both trips fit, yet left coordinate 2 moves from
$-6a$ to $6a$. Its difference needs more than `i64`, and undoing the
edit alone refuses. Replay `cargo test --locked --offline --features experimental --lib matched_returns_can_need_a_wider_difference`.

**One round transmits one coefficient.** After the left lap the middle is $x_6\delta$; after the right lap the receiver is $x_6(-1,-3,-5,-4,-3,-2,-1,-3)$ in the matched end basis. Thus a nonzero **null** middle pulse drives a nonzero receiver. Seven sender directions are invisible in that first reading. Starting at node 0 instead of node 6 gives the same first pulse only in round 7. Running right before left delays the node-6 pulse until round 2; giving the receiver a separate, initially zero middle eliminates transfer.

**Eight rounds transmit the whole labelled input.** The [exact relay test](../../../examples/pump_entry/shared_middle.rs) `shared_middle_relay_recovers_the_sender_at_round_eight` propagates all eight sender basis vectors. Their $8\times8$ receiver snapshots have determinant zero in rounds 1–7 and **+1 in round 8**, so the whole receiver at round 8 determines every integer sender input by an integer inverse. The same test carries the controls above: right before left misses the round-one pulse, and a receiver with its own quiet middle stays zero in every round. What identifies a transfer is therefore the quiet initial middle and receiver, the lap order, and a shared rather than disconnected middle. Neither result says the receiver equals the sender, gets half its energy, or can decode with unknown initial middle or receiver states. The timing belongs to this ordered pair of laps, not to rank 12 alone.

**A tape is not a snapshot.** The snapshot reads all eight receiver coordinates once, after round 8. The tape reads one coordinate, receiver coordinate 0, once after each of rounds 1 through 8. As a map from the eight sender coordinates the tape also has determinant **+1**. `shared_middle::decode_tap` applies its integer inverse, and [`quiet_tap_and_decoder_are_two_sided_integer_inverses`](../../../src/experimental/shared_middle.rs) checks both compositions on every basis vector. For example, the first two readings $a,b$ give $x_6=-a$ and $x_5=2a-b$. The eighth reading is necessary. With zero-based labels the sender $e_1+e_7$ and silence agree on seven readings, and only the eighth, $1$ against $0$, separates them.

**What the tape cannot verify.** In the unbounded integer model every integer tape has an integer preimage, so the inverse accepts any tape. A unit impulse in an unknown starting middle gives a tape that decodes to a nonzero sender, and that sender's quiet replay reproduces the tape exactly. Noise likewise reads as a different message. A finite implementation refuses only by word range: `decode_tap` returns `None` when the preimage leaves `i64`, and `round` does so when an intermediate value overflows. Neither refusal diagnoses noise or the initial middle ([`tap_refuses_word_overflow_but_cannot_detect_an_unknown_middle`](../../../src/experimental/shared_middle.rs)).

**Which receiver coordinate should you sample?** All eight distinguish senders, but only coordinates **0 and 6** decode *every* integer tape. For tap $j$ let $A_j$ map the sender to its eight successive readings. Use unit pulses in the tap-0 tape as sender coordinates (an integer change of basis, determinant $+1$). No tap responds before a pulse arrives. At arrival tap $j$ reads $-g_j$, where $g=(-1,-3,-5,-4,-3,-2,-1,-3)$ is the first-round response above and tap 0 reads one. Thus the matrix in this basis is lower triangular and $\det A_j=g_j^8$: in order, **1, 6561, 390625, 65536, 6561, 256, 1, 6561**. A larger index rules out some tapes, not every single-word substitution: $A_j\operatorname{adj}(A_j)e_i=(\det A_j)e_i$. Adding that to a legal tape changes just sample $i$ and leaves the tape legal.

For detection, erasure repair and substitution correction, [compare checks on the relay tape](relay-checks.md).

**Which sender control changes my reading?** Let $r$ be the right end after $k$ rounds. Pick a receiver root $w$ and read its pairing $w^{\mathsf T}Hr$, where $H$ is the marked $E_8$ Gram matrix. To calibrate that scalar against all eight sender controls, put $w$ alone at the right end of a fresh relay, undo $k$ rounds, and take the eight **pairings** of the returned left end. These are exactly the changes the receiver would measure in eight separate forward trials, adding one to a different sender coefficient each time. For $k=1$, $w=e_0$ and sender control 6, the change is **+1**. The raw receiver coefficient changes by $-1$; the raw returned sender coefficient is $2$. Neither is the requested pairing.

This is a discrete adjoint calculation. Write $B$ for the left-to-right block of the forward rounds and $D$ for the right-to-left block of their inverse. The full clock $U$ preserves the form, so pairing $U(x,0,0)$ with $(0,0,w)$ is the same as pairing $(x,0,0)$ with $U^{-1}(0,0,w)$. The ends are orthogonal to the middle, giving $B^{\mathsf T}H=HD$. In particular $\det D=\det B$: rounds 1–7 have blind directions; at round 8 the determinant is $+1$. The inverse transfer is the **adjoint** of the forward transfer, not generally its matrix inverse.

**Can the return identify a remote edit?** Keep the sender's initial local snapshot. At turnaround add an integer edit $d$ on the right, then unwind the full relay. The final minus initial left snapshot is $Dd$, even with unknown initial middle and right states: the unchanged part unwinds exactly. At round 8 the eight differences identify $d$ **if the right end was the only writer**, provided the round and undo calls stay in range. This is not attribution. Adding one to middle coordinate 3 instead gives the *same* left change as the right edit $(0,-1,1,-1,2,-1,1,0)$, including $-106$ on coordinate 0. The [witness](../../../examples/pump_entry/shared_middle.rs) checks the forward changes, reverse probes, untouched return and this collision: `cargo test --locked --offline --features experimental --example pump_entry shared_middle_adjoint`.

**Which coordinates changed if both ends of the return channel can be edited?** Allow a single turnaround edit to the eight right and four middle coordinates, none to the left. Save the left reading at each outward state. After each undo, subtract the reading saved at that **same state on the outward leg**. Linearity cancels even an unknown initial state. Twelve exact differences of the one fixed tap $L_7-L_0$ determine the twelve signed edits; no quiet start is needed. This locates a change, not its author. A later write, a missing reference, or a word-range refusal falls outside the experiment.

**Why twelve?** Take the right edit $(0,3,6,0,3,0,-3,9)$ together with middle edit $(0,9,-7,1)$. Against no edit, **all eight** left coordinates agree through undo 11. At undo 12 the tap difference is 3. No instrument reading only those earlier left states can decide which happened. The earlier round-eight example ties just one snapshot: if the trip is long enough, its two candidate edits give different $L_0$ changes at undo nine.

**Why this tap?** Build the twelve rows from undos 1 through 12 on each unit edit. The absolute determinant for $L_0$ is 12,288; for $L_7-L_0$ it is **3**. At each undo the hidden registers feed the left through just one vector, $\theta=(2,4,6,5,4,3,2,3)$. After subtracting the left register’s own evolution, the new contribution is an integer multiple of $\theta$. A tape of a fixed tap $c$ is therefore a triangular transform of those twelve input multiples with diagonal $c\cdot\theta$: the raw tap reads twice the incoming unit, the difference tap once. This accounts for the factor $2^{12}$.

For the difference tap, an integer tape $y$ is legal exactly when $(1,-1,-1,1,0,-1,0,-1,-1,0,0,1)\cdot y=0\bmod 3$. Every basis tape passes and this one check cuts out an index-three subgroup, already the index of the image. Thus a legal tape has one integer preimage, not every tape is legal, and an error of three in one reading can pass. The factor three cannot be removed by choosing another integer linear reading of the left, even later: the middle vector $(0,0,1,-1)$ pairs to zero modulo three with the whole lattice (the $A_2$ block sends $(1,-1)$ to $(3,-3)$). Every root reflection fixes it modulo three. Its left trace is always zero modulo three although the edit is nonzero there in the middle. This is an obstruction to an integer inverse on *arbitrary* tapes, not loss of a direction in exact unwrapped readings.

**What survives wrapping?** If each difference is known to lie in a specified interval of $m$ consecutive integers, lift it there and check the integer sequence. Without that range guarantee, reducing modulo **any** power of two makes every sequence possible. For example the tape ending in 1 after eleven zeros is impossible over the integers. Yet the edit hidden through undo 11 gives a final 3, hence 1 modulo 2. Three copies of that edit give 9, hence 1 modulo 8. Neither modulo 3 nor modulo 9 can a legal tape end in that single 1.

More generally let $A$ be a square integer matrix with $q=|\det A|>0$. Suppose a row $h$ starts with 1 and $hA=0\bmod q$. Then for $m>0$,

$$Ax=y\bmod m\quad\text{is solvable exactly when}\quad h\cdot y=0\bmod\gcd(q,m).$$

Indeed $A\mathbb Z^n$ lies in the kernel of $h$ modulo $q$. Both have index $q$: the first by the determinant, the second because the first coefficient makes the map onto. They coincide. A lift $y+mz$ belongs to this kernel exactly when $m(h\cdot z)=-h\cdot y\bmod q$. Varying just $z_1$ gives every integer for $h\cdot z$, so Bézout’s identity gives the criterion. Surjectivity matters: for $A=(3)$ and $m=9$ the zero row would admit 1.

**Legality is not integrity.** To check only whether some edit fits, use a modulus divisible by three and accumulate the signed sum above modulo three. For a binary word, a protected sum taken *before* wrapping tells whether the original sequence passed, but it is always zero for legal input. It cannot detect later changes.

To detect changes in the **signed sum modulo three of transmitted residues**, protect that value instead. Use representatives $0,\ldots,m-1$. At modulus 8 this costs exactly three distinguishable states (two fixed bits): legal tapes ending in $0,9,18$ transmit $0,1,2$ after the same eleven zeros. Any two sharing a tag would let one replace the other. Even this check misses a change from 0 to 3, or a change in a position of weight zero. It neither authenticates the sender nor recovers the edit.

Run `cargo test --locked --offline --features experimental --example pump_entry shared_middle_return_tape` for reconstruction on a nonquiet round trip, an impossible tape, and the eleven-round collision.

For a **known** point number, [compare three shares with two copies](reader-shares.md). Storage and placement do not measure the relay.

**Can the middle carry a signal without moving either end?** A
[null handoff](null-handoff.md) needs a reflection between laps.
Without it, the next end changes. With it, one signed multiple
passes unchanged, but two tilted inputs can look exactly like three.

## What crosses when a reflection chain actually joins the ends?

Join the long-arm tips (node 6 in each marked $E_8$) by $k$ new nodes. This is a different construction from sharing an orthogonal complement: **now the dynamics are specified**. Color the tree in two colors with left node 0 black. One lap reflects all black nodes, then all white nodes. A reflection updates its coordinate to the sum of its neighbors minus that coordinate.

Write $F=x^3-x-1$, $R=x^3+x^2-1$. For every integer $k\ge0$, the characteristic polynomial $C_k$ on the $16+k$ formal wall coordinates satisfies
$$ (x-1)C_k=x^{k+11}F^2-R^2.$$
In the tree matching expansion, each unmatched vertex contributes $x+1$ and each matched edge contributes $-x$. Lengthening the joining path gives the recursion $C_{k+2}=(x+1)C_{k+1}-xC_k$. The right-hand side of the identity obeys the same recursion in $k$, so checking $k=0,1$ proves it for all path lengths. The [integer matrix witness](../../../examples/pump_entry/joined.rs) checks both initial cases and every length through 9.

For odd $k=2h+1$ the end swap preserves colors. On swap-odd vectors the middle coordinate is zero, giving the ordinary rung $E_{8+h}$. On swap-even vectors both neighbors of the middle have the same coordinate: their coefficient in the middle update is **two**, while the reverse coefficient is one. The folded law is $x^{6+h}F-R$. The witness computes **both** characteristic polynomials on sector bases (one representative per pair, and the fixed middle only in the even basis). Their product is $C_k$. For even $k$ the swap exchanges colors: it conjugates the lap to its **inverse**, not to itself, so those restrictions of one lap do not exist. Nor does even $k$ exclude all ordinary rung factors: exact division for $k=0,2,4,6,8$ finds none except $E_4=\Phi_5$ at $k=8$.

The formal Gram determinant is $C_k(1)=k-3$. Each marked $E_8$ splits off integrally because its Gram matrix has integral inverse. For $k\ge1$ the ends are orthogonal. Removing both leaves the tridiagonal path with end diagonals reduced by two each (the inverse tip entry is two). Thus for $k=1$ the remaining square is $-2$; for $k\ge2$ the end diagonals are zero. The internal $A_{k-2}$ is positive, and a zero end paired nontrivially with its neighbor gives a negative direction. The determinant then gives one negative direction for $k=2$, one negative and one null for $k=3$, and two negative directions for $k>3$. At $k=0$ the ends themselves meet; eliminating one end subtracts a rank-one positive form from the other, and determinant $-3$ gives signature $(15,1)$. These signatures concern the form, not the group growth rate.

**At $k=2$ the remainder is exactly $U$.** The two path nodes, each minus its integral shadow in its own $E_8$, are null and pair to $-1$: the joined lattice is $E_8\oplus E_8\oplus U\cong\mathrm{II}_{17,1}$, the rank-18 row of [the null-line table](#add-a-hyperbolic-plane-then-choose-a-null-line). Hang a third $E_8$ on the first path node beside the left end: that node's remainder has square $2-2\cdot2=-2$, the other's stays null, and the even plane $\left(\begin{smallmatrix}-2&-1\\-1&0\end{smallmatrix}\right)$ of determinant $-1$ is again $U$. So three joined ends give $E_8^3\oplus U\cong\mathrm{II}_{25,1}$. The null line they exhibit returns $E_8^3$; Leech still needs [a different marked null line](#add-a-hyperbolic-plane-then-choose-a-null-line). Test: `pump_entry` filter `joined_e8_ends_leave_an_exhibited_hyperbolic_plane`.

**The 19 walls at $k=3$ are not a rank-19 Lorentzian lattice.** In $E_8^A\oplus E_8^B\oplus U$ take null $e,f$ with $(e,f)=-1$ and let $\theta_A,\theta_B$ be the highest roots at the two ends. The intervening walls are $e-\theta_A,\ f-e,\ e-\theta_B$, in that order. Their pairings with the sixteen simple roots give exactly the diagram: $\theta$ pairs to one only at the long tip. The first two extra walls suffice to recover $e,f$ integrally; both affine null roots represent the **same** $e$. Their difference spans the primitive relation, fixed by every reflection. This realizes the second Vinberg diagram in [Heckman, *Coxeter Groups*, §5](https://www.math.ru.nl/~heckman/CoxeterGroups.pdf), with affine subsystems $2\widetilde E_8$ and $\widetilde D_{16}$. The wall Gram has signature $(17,1,1\text{ null})$ and determinant zero; the quotient has signature $(17,1)$ and determinant $-1$. Dropping the redundant eigenvalue one gives its lap law
$$\Phi_1\Phi_2\Phi_3\Phi_5\Phi_8 (x^6-x^4-x^3-x^2+1).$$
The Salem root lies between $1.401268$ and $1.401269$ (exact signs). Its trace cubic $y^3-4y-1$ has one root in each of $(-2,-1),(-1,0),(2,3)$ and no rational root. The sextic is irreducible: in the real cubic field $y^2-4$ cannot be a square since it is negative at a real conjugate. Thus the other four roots besides the expanding and contracting pair are on the circle.

**Hang $m$ affine ends on one shared wall.** The 19 walls are the case $m=2$: two affine $E_8$ diagrams whose long tips (mark one) meet the middle wall. Hang $m$ of them there. Laps of different blocks commute. One tick is every block's lap and the shared reflection, and on a tree their order does not change the law. With $\widetilde E_8=(x-1)^2\Phi_2\Phi_3\Phi_5$, the law on all $9m+1$ walls is
$$\widetilde E_8^{\,m-1}P_m,\qquad P_m=mE_{10}-(m-1)(1+x)\widetilde E_8 .$$
$P_1$ is Lehmer's $E_{10}$. With $P_2=\Phi_8\,(x^6-x^4-x^3-x^2+1)$, $\widetilde E_8P_2$ is the law above with the redundant eigenvalue one restored. Three ends give $P_3=x^{10}-x^9-2x^8-x^7+x^6+x^5+x^4-x^3-2x^2-x+1$, whose stretch lies between $2.044$ and $2.045$ (exact signs). That is past 2, which [three-armed stars never reach](trees.md). Relabelling the blocks commutes with the tick and fixes the shared wall, so its whole orbit stays on the ten-dimensional diagonal, and spans all ten (`Cartan::orbit_span`). Two of the ten are the cusp's null pair: the returns $-(\delta,T^n\delta)$ of one block's null root $\delta$ (`Cartan::returns`, $\delta$ from `Cartan::radical`) give eight positive pivots and then close (`rank::cusp_pivots`). The $9(m-1)$ block differences pair to zero with the diagonal, but $m-1$ of them, the differences of null roots, lie in the form's radical: the form on $9m+1$ nodes has rank $8m+2$ (`Cartan::form_rank`). The remaining $8(m-1)$ are lattice directions that no scalar return from that wall ever reads. Modulo the two relations among the null roots, thirty ticks return every difference, while the diagonal grows. **Checked** on `Cartan::affine_e8_ends`, as whole-diagram laws against the library's affine $E_8$ and $E_{10}$: `cargo test --features experimental --lib cartan::tests::affine_e8_ends`.

On that quotient, [the long tips and the shared wall](tips.md) see different things. With three ends, even the entire tip history misses one direction modulo eleven. A single signed wall reading at any lap restores it.

**Can two readings tell which way a difference ran?**

Yes, even though their **area** cannot. Use an unforced block difference, not
the growing diagonal. On `Cartan::star([1,2,5])` take the labelled lap
$s_0\cdots s_8$ (rightmost first). Each reflection fixes the null root.
Dividing the affine law above by $x-1$ leaves $(x^2-1)\Phi_3\Phi_5$ on the
positive quotient. Hence the lap is orthogonal there, with perpendicular
four-spaces $V_6$ (fixed, sign and order three) and $V_5$ (order five).
These are **not** the two golden projections of the finite $E_8$ clock.

Choose orthonormal quaternion coordinates $(p,q)$ on $V_6\oplus V_5$ and
normalize to unit length. Take the [Hopf reading](../golden/icosian.md)
$(w,h)=(2p\bar q,|p|^2-|q|^2)$. The first reading forgets a common right
unit. Wait six or twelve laps: $p$ stays fixed. Write $q=z+u j$ with $z,u$
complex and $\zeta=\exp(2\pi i/5)$. In oriented plane coordinates the
forward step sends $(z,u)$ to $(\zeta^a z,\zeta^b u)$. At six laps
$(a,b)=(2,\pm1)$ since $6\equiv1\bmod5$; at twelve double both exponents.
Choose the first plane's positive sense as shown; the frame's handedness
determines the second. This calibration works in any given orthonormal
frame: a change preserving orientation is $q\mapsto A q B$ for unit
quaternions (fix the image of $1$, then rotate the imaginary axes by
conjugation). It only conjugates $q\bar q'$ by $A$. Reversing one plane
exchanges the two cases.

For a mixed state ($p,q\ne0$), form $y=w_0^{-1}w_L=q\bar q'/|q|^2$ from
the ordered readings. Put $r=|z|^2,\ s=|u|^2$. Direct multiplication gives
$$
(r+s)y=r\zeta^{-a}+s\zeta^{-b}+zu(\zeta^a-\zeta^b)j.
$$
Thus the calibrated $i$ component is a weighted mean of two negative sines
at $(2,1)$, two positive ones at $(4,-2)$. **Use six laps in the first
handedness, twelve in the other.** Its magnitude is at least $\sin(36^\circ)$,
even when one plane is empty. Backward motion negates both exponents and
reverses the sign. Near either pole the raw signal shrinks with $|w_0|$;
at a pole the readings are constant. The bound is for the ratio, not for
noisy measurements.

From the same start both directions give the same dot product
$h^2+|w_0|^2\operatorname{Re} y$, hence the same Gram area. The signed
component separates histories without recovering the hidden phase:
common right complex phases commute with these two plane rotations.
This is a decision about a reversible clock.

**Why not always six?** At the failing lag take $(a,b;r,s)=(2,-1;\phi,1)$
for six laps or $(4,2;1,\phi)$ for twelve, with
$\phi=(1+\sqrt5)/2$. Start $p=q$, $z=\sqrt r,\ u=\sqrt s$, then normalize
the pair. For the backward run start again with $p=q$ but replace $u$ by
$-\zeta^{a+b}u$ before normalization. Both start at $(1,0)$ on the sphere.
The complex part of $y$ is real since $\sin72^\circ=\phi\sin36^\circ$;
the phase change exactly compensates the reversal in the $j$ term.
Even the **full** second readings coincide. [Exact replay](../../../examples/pump_entry/affine_direction.rs):
`cargo test --features experimental --example pump_entry affine_direction`.

**Measured transfer.** Start with simple root 0 of the *right* block, of squared norm two. At lap $t$ report the squared norm of the orthogonal projection into the left $E_8$, divided by two. If $z$ is the neighboring bridge coefficient (right tip at $k=0$), the projection has left simple-root coordinates $v_A-z\theta_A$. This reproduces all eight pairings; merely dropping the bridge coordinates does not. For odd paths the same projected amplitude is half the sum of the projected swap-even and swap-odd histories starting at $v+Sv$ and $v-Sv$. Square **after** recombining. On the 19-wall diagram the projection ignores the null relation and thus gives the quotient reading.

| Middle nodes | First nonzero lap | Lap 10 | Lap 30 | Lap 60 |
|---:|---:|---:|---:|---:|
| 0 | 3 | 26 | 50,862,689 | 161,903,963,400,087,747 |
| 1 | 4 | 14 | 16,542,288 | 28,025,599,423,786,176 |
| 3 (Vinberg) | 5 | 6 | 4,961,168 | 3,067,793,636,864,027 |
| 9 | 8 | 1 | 484,955 | 61,755,726,578,722 |

`cargo test --features experimental --example pump_entry joined_port_transfer -- --nocapture` prints every lap 1–60 for every path length 0–60. For this input and color order the first nonzero lap is $3+\lceil k/2\rceil$ throughout that finite grid. The positive end-block reading can exceed the input norm because the **whole** conserved form is indefinite.

**Two perpendicular contacts per end read everything. (Proved.)** A contact reading pairs one wall with the lapped state before any squaring. For $k$ affine ends on the shared wall the state lives in the unimodular lattice $E_8^k\oplus U$ of rank $8k+2$. Read local labels 1 and 5, which are perpendicular, on every end at laps $0,1,2,3$, and once more on one chosen end at lap 4. That is $8k+2$ integers, and they determine the state over $\mathbb Z$ for every $k$. Write the state as one positive part $p_h$ per end plus $(u,v)$ for the hyperbolic plane, with $p'=Mp+bv$, $u'=v$, $v'=u+kv+\sum_h c\,p_h$. Subtract the chosen end from each other end. The differences then evolve by $M$ alone, and four snapshots of the two contacts recover each one with determinant $-1$. With the differences known, five snapshots of the chosen end recover its part and $(u,v)$ with determinant $-1$. That determinant is a polynomial in $k$ of degree at most 20, and it equals $-1$ at the 21 integers $k=0,\dots,20$, so it is $-1$ identically. The whole schedule therefore has determinant $\pm1$; the sign depends on the order in which readings and coordinates are listed. Among the 28 perpendicular label pairs on an end, no other one keeps both determinants units for every $k$. For example, $(0,6)$ recovers the differences with determinant 1, but the same degree argument gives $k$ for the second determinant, so its readings fix the state only up to index $k$.

**One contact per end takes nine snapshots. (Proved.)** For every $k\ge2$, read label 0 on the first end and label 4 on all the others at laps 0 through 7. At lap 8 read only the first two ends. These $8k+2$ readings suffice; eight snapshots give only $8k$ numbers.

Subtract the second end's readings from each later end's. Write $a$ for the label-4 pairing row. The eight rows $aM^j$, $0\le j<8$, have determinant $+1$, so their adjugate recovers each initial difference $p_h-p_2$ over the integers. Subtract the response to those differences from the first two records. This leaves nine pairs on the 18 coordinates $(p_1,p_2,u,v)$ with all later ends equal to the second. At $k=2$ there is nothing to subtract.

Only the last row of the [lap](tips.md#two-equations-for-the-readings) changes:
$$v'=u+2v+c p_1+c p_2+(k-2)(v+c p_2).$$
Why do nine determinant checks settle every $k$? Run the two-end lap with eight extra unknowns $z_0,\ldots,z_7$, adding $(k-2)z_t$ to $v'$ at step $t$. Append the eight equations $z_t-v_t-c p_{2,t}=0$ to the 18 readings. Their block on the $z$ columns is lower triangular with diagonal one: the state at $t$ uses only earlier inputs. Eliminating them therefore leaves the reading determinant unchanged. Before elimination only those eight columns depend on $k$, each linearly, so the degree is at most eight. With label 0 before label 4 at each lap, the determinant is $-1$ at $k=2,\ldots,10$, hence identically $-1$.

Replay `cargo test --features experimental --lib cartan::contacts` for both certificates, the wall Gram and lap comparison, and the full one-contact schedules at $k=2,\ldots,5$.

## Glue three blocks; do not just stack them

Let $\phi=(1+\sqrt5)/2$. The icosian ring $\mathcal I$ has rank four over $\mathbb Z[\phi]$ and hence rank eight over $\mathbb Z$. With the conventional twisted field-trace metric it gives $E_8$ (Conway–Sloane, Ch. 8). In one quaternionic embedding its 120 **norm-one** elements are the binary icosahedral group: the 8 signed coordinate units, 16 signed half-units $(\pm1,\pm1,\pm1,\pm1)/2$, and 96 even permutations of $(0,\pm1,\pm\phi,\pm\phi^{-1})/2$. They are the vertices of a 600-cell. These are not all 240 roots of the rational trace lattice, nor all invertible icosians.

The [golden metric calculation](../golden/icosian.md) identifies the two embedding energies with the two Coxeter projectors on an explicit eight-vector basis, not just at the quaternion units.

[Tits (1980)](https://doi.org/10.1016/0021-8693(80)90025-3) constructs a **rank-three icosian lattice** whose trace lattice is Leech. For two distinct maximal right ideals $P,P_0$ over 2, the triples in $\mathcal I^3$ obey $x\equiv y\equiv z\pmod P$ and $x+y+z\equiv0\pmod{P_0}$ ([coordinates and normalization](https://arxiv.org/html/2609.22842v1#S6.E75)). Without these congruences the three ordinary $E_8$ blocks still have roots. [Nebe, *Golden lattices*, §3.3](https://doi.org/10.1090/conm/587/11676) identifies the rank-12 golden structure.

**One marking gives both constructions.** In the icosian **root** chart, [Wilson’s](../leech/shell.md) $Ls$ and $L\bar s$ become
$$P_0=h\mathcal I,\qquad P=\bar h\mathcal I,\qquad h=(-1+\sqrt5\,i+j+k)/2.$$
Right multiplication by $s$ becomes **left** multiplication by $h$; conjugating to the tick chart reverses sides. The block square is $2f(N(x))$, where $f(a+b\phi)=a+b$, so Wilson's half sum gives $\sum f(N(x_i))$. This identifies the metric, tick and glue, not octonion and quaternion multiplication.

**Recover the marking from eight readings.** Number the Wilson axes $e_0=1,e_1,\ldots,e_7$. Write $R_jx=xe_j$ and compose [Wilson’s rotations](https://webspace.maths.qmul.ac.uk/r.a.wilson/pubs_files/octoConway.pdf) rightmost first:
$$V=(I+R_2)(I-R_1)/2,\quad D=(R_3-R_4)(R_4-R_5)(R_5-R_6)(R_6-R_7)/4,\quad C=VD^2.$$
Pair $x,Cx,\ldots,C^7x$ with $e_7-e_0$, use the [unit decoder](../golden/icosian.md#can-eight-signed-readings-recover-the-state), then conjugate. On a basis of $L$ the [exact replay](../../../examples/pump_entry/hermitian_corner/bridge.rs) checks the Gram matrix, the ordered tick and both right products. Equal Gram matrices suffice because both lattices are unimodular. Conjugation by $C$ cycles the five Hopf operators $\Gamma_j=R_1R_2R_j$ in order $(3,5,7,4,6)$. Their sum gives
$$\Phi=(I+\textstyle\sum_{j=3}^7\Gamma_j)/2=I+C^6+C^{-6}.$$
This acts by $\phi$; without the identity the Coxeter sum acts by $\phi-1$.

**Why maximal?** $h\bar h=2$ and $h+\bar h=-1$, so both ideals contain $2\mathcal I$ and sum to $\mathcal I$. Each has index $2^4$ by norm scaling, hence their intersection is $2\mathcal I$. This also turns Wilson's pair sums into differences modulo $P$. Each quotient has dimension two over the central $\mathbb F_4=\mathbb Z[\phi]/2$. A larger proper right ideal would give a line on which right actions commute. Impossible: for $q=(i+\phi j+(\phi-1)k)/2$, $(iq-qi)^2=-3$, a unit modulo two. Nor is either ideal two-sided: a two-dimensional unital algebra over a field is commutative.

Apply $C$ or $\Phi$ to all three blocks and the glue survives. Only $C$ preserves length. For $x\in P\setminus2\mathcal I$, the triple $(x,-x,0)$ passes, but choosing $\Phi$ on the first block and $I-\Phi$ on the second gives total $(2\Phi-I)x\equiv-x\ne0\pmod{P_0}$. Replay: `cargo test --locked --offline --features experimental --example pump_entry half_product::bridge`.

**Can tangent pairs balance without undoing a pair?** Fix a contact $p\in\mathcal I$ and allow both signs of every root in selected nonzero classes modulo $P$ (or use $P_0$ throughout). One step in direction $r$ inverts first about $p-r$, then about $p+r$, both radii $\sqrt2$. In the chart $y=2(x-p)/\|x-p\|^2$ the spheres become the parallel mirrors $r\cdot y=-1,1$. Their product adds $2r$. Thus a sequence returns every point exactly when its directions sum to zero. Exclude using both $r$ and $-r$ anywhere; otherwise a step and its inverse suffice.

The shortest return takes **three** steps if the allowed classes contain $a,b,a+b$, **four** for any other set of at least two classes, and is **impossible** with fewer.

* Each nonzero class gives eight orthogonal axes. Multiplication by $h$ or $\bar h$ doubles squared lengths, so all squared lengths in the ideal are multiples of four. No root lies in the zero class, and distinct nonopposite roots in one class must have squared distance four, hence are orthogonal. The 240 roots fill all 15 nonzero classes to capacity. In one such frame balance requires opposite steps.
* Pick a root $r$ in class $a$ and a different frame $b$. Pairing $r$ with one root on each axis of $b$ gives integers $0,\pm1$ whose squares sum to $2\|r\|^2=4$. Thus four signed choices $s$ have $r\cdot s=-1$. Then $-r-s$ is a root in class $a+b$. Conversely any three-step return needs precisely such classes, since every class is its own negative.
* If $a+b$ is unavailable, choose two of the four, $s,t$. They are orthogonal, so $u=-r-s-t$ has square two, lies in $a$ and is orthogonal to $r$. The four steps balance without any opposite pair.

The `half_product::bridge` replay constructs both returns across every pair of frames. This is exact cancellation at a shared contact, not convergence toward it.

**GA card · metric versus integer labels.** In the $E_8$ trace chart, the quadratic form is a weighted sum of the ordinary quaternion norms in the two real embeddings. Thus the squared lengths of the two orthogonal real projections add in trace-metric units, but the projections are not independent integral coordinates.

### Can opposite steps cancel after the contact moves?

**A nonzero drift cannot be undone at a different contact, even by repeating the lap.** Run [tangent pairs](points.md#when-do-the-mirrors-return-a-point) at a lattice contact $p$ with root sum $v$, then at $p+d$ with sum $-v$, using the same $E_8$ axes. The lap is the identity if $v=0$ or $d=0$. Otherwise the translations $2v,-2v$ use **different origins of inversion**. Just moving the contact can turn the intended cancellation into a Salem stretch.

Put $4m=\|v\|^2\|d\|^2$ and $k=v\cdot d$. For $v,d\ne0$ the integers $m\ge1$ and $k$ decide the motion:

| Test | Motion of the lap |
|---|---|
| $m=1,\ k=0$ | Parabolic: one fixed boundary point |
| $k=0$ with $m>1$, or $k^2=4m$ | Pure boost |
| $k^2=2m-1$ | Boost with a half-turn |
| All other cases | Degree-four Salem stretch and turn |

Translate $p$ to zero. In a complex plane containing both vectors take $v=V>0$ real and write $d$ as a complex number. Inverting to $2/\bar z$, adding $2V$ and inverting back gives $A(z)=z/(1+Vz)$. The lap is $T_d A^{-1}T_{-d}A$ for translation $T_d$. Multiplying the determinant-one matrices gives trace
$$\tau=2+(Vd)^2,\qquad Vd=k\pm i\sqrt{4m-k^2}.$$
The plane suffices: after combining each run into one translation, the lifted inversions and translations fix its transverse coordinate vectors. Now $|\tau-2|=4m\ge4$ excludes the open interval $(-2,2)$. Equality at $\tau=-2$ requires perpendicular roots. This is not the identity: the two runs have different unique fixed points. It is therefore parabolic. Otherwise one matrix eigenvalue $s$ has $|s|>1$ and the [boundary multiplier](../../research/phase/salem/exchange.md#two-spirals-with-separate-centres) is $s^2$ up to inversion.

**Why no other degrees?** Since $s+1/s=\tau$, the stretch trace $Y=|s|^2+|s|^{-2}$ and turn trace $W=2\cos(2\arg s)$ satisfy
$$Y+W=|\tau|^2,\qquad YW=2\Re(\tau^2)-4,\qquad
 (Y-W)^2=|\tau^2-4|^2=(16m)^2\big((m-1)^2+k^2\big).$$
The last factor lies between $(m-1)^2$ and $(m+1)^2$. At the endpoints $\tau$ is real, giving no turn. The only interior square is $m^2$, when $\tau$ is purely imaginary and the multiplier negative. Otherwise $Y>2$ and $-2<W<2$ are quadratic conjugates. As for [four intersecting mirrors](growth.md#can-every-pair-return-while-the-four-mirrors-stretch), $Y^2-4$ cannot be a square in that field because its conjugate is negative. Thus the reciprocal law is an irreducible Salem quartic.

For $v=e_1+e_2$ and $d=e_1+e_3+e_4+e_5$ in the even-sum integer part of $E_8$, $Y,W=22\pm16\sqrt2$ give $X^4-44X^3-26X^2-44X+1$. [Replay the mirrors](../../../examples/pump_entry/salem/conformal_chart.rs) for this case and the exceptions: `cargo test --locked --offline --features experimental --example pump_entry moving_contact`.

### When do two ideal tests rule out a return?

**Fix both right residues of every center, and the final null line tells
you the entire sequence of inversions**, apart from adjacent cancellations.
Fixing one right residue and one left residue need not do that.

Use the [rank-ten lattice](star.md#where-is-the-first-hyperbolic-cusp)
$\mathcal I\oplus U$ with null pair $(e,f)=-1$. As in the
[null chart](#can-a-boost-double-the-step-between-ideal-corners), put
$N(x)=f+x+\|x\|^2e/2$ and $r_c=N(c)-e$. Choose centers $c\in\mathcal I$;
this is a choice of reflections, not the native Coxeter order. Since
$$r_c^2=2,\qquad (r_c,r_d)=2-\|c-d\|^2/2,$$
the reflection $R_c X=X-(X,r_c)r_c$ sends the line of $N(x)$ to that of
$N(c+2(x-c)/\|x-c\|^2)$, exchanging $N(c)$ and $e$. Thus the mirror in
this chart is a sphere of radius $\sqrt2$.

With centers in $h\mathcal I$ the minimum squared gap doubles from 2 to
4 by norm scaling. Even requiring membership in $\mathcal I h$ as well
allows $0,h$. Their mirrors are orthogonal: $(R_0R_h)^2=I$ without
adjacent cancellations. Instead fix both residues modulo $h\mathcal I$
and $\bar h\mathcal I$. Differences now lie in $2\mathcal I$, so distinct
centers have squared gap at least 8. Their **open** balls are disjoint.

Launch $X=e$ and apply a word with consecutive centers distinct. Each
nonempty word leaves the ray strictly inside the last ball: the first
step lands at its center and every next inversion takes an exterior point
inside. Thus from an exact terminal line in this orbit, find the unique
allowed ball containing its chart point, reflect again and repeat to $e$.
No nonempty reduced word returns $e$. This does not exclude fixed lines:
two tangent mirrors both fix the line through their contact $N((c+d)/2)$.

**How far does the marked ray move?** Use its primitive integral generator
with positive height $H=-(e,X)$ after launch. After $n$ steps,
$$H\ge n^2,$$
with equality for $n\ge2$ exactly for an alternating tangent pair. Indeed,
start every $b_c=-(X,r_c)$ at 1. Reflecting at $c$ with value $a=b_c$
adds $a$ to $H$, negates $b_c$ and adds at least $2a$ to every other
entry. Only the last entry is negative. Hence the successive values obey
$a_1=1,\ a_2\ge3,\ a_{j+1}\ge2a_j-a_{j-1}$ by induction. Summing
$a_j\ge2j-1$ gives the bound. Equality requires gain exactly two at
every step after the first and, from step three, the center used two
steps earlier.

Repeat a word of length at least two with distinct neighbors also across
the join. Unless it alternates at tangency, height grows at least
exponentially in repeats: three successive distinct centers give
$a_{j+1}>2a_j$, as does a gap above tangency (gain at least three).
This is growth of an integer representative, not distance on the sphere.
Every reflection is an integral isometry, so the unmarked null quotient
$X^\perp/\mathbb ZX$ stays $E_8$ and reveals none of the word.

**What if the line was never in the orbit?** For a primitive integral
null line choose $X=u e+v+Hf$ with $H>0$, or accept the line of $e$ at
height zero. Test the point $x=v/H$ against the allowed open balls. A
miss, including a point on a mirror, rejects the history. Inside the
unique ball at $c$, invert and repeat. The new integer height is
$H\|x-c\|^2/2<H$, so this always stops. Reversing the steps from $e$
proves acceptance; any other stop certifies a miss after a forced suffix.

There are at most 18 candidates per step. Subtract the known coset
offset. In Wilson coordinates $2\mathcal I$ has either all even or all
odd coordinates. For each parity round to the closest entry on each
axis, then try changing just one to its second closest. Two such changes
already cost at least two in squared distance. Check lattice membership
and the strict distance bound on each candidate.

For a false hit take centers in $2\mathcal I$ and write
$r=e_0+e_2,\ y=3e_0+e_1,\ q=e_0-e_1$ in that chart. Both
$R_{2q}(e+2r+4f)$ and $R_{2q}(5e+2y+4f)$ have height 13, middle
coordinate in $2\mathcal I$ and apparent last center $2q$. Undoing it gives height
4 in both cases. The first remainder is $R_0R_{2r}e$. The second stops:
$\|y-4z\|^2\ge10$ for $z\in\mathcal I$. Half-integral $z$ costs at least
24 on the last six axes; among integral points only $e_0$ could beat 10,
and its coordinate sum is odd.

**How many mirrors can switch freely?** Require a uniform bound on $H$
from $e$ over **every** word, not just a return on one schedule. With both
right residues fixed, one mirror is the maximum. With just the
$h\mathcal I$ residue fixed, the maximum is **nine**.

Indeed all squared gaps are multiples of four. Any gap of square at least
eight permits unbounded alternation by the same two-center estimate.
Otherwise all distinct pairs have squared gap four, so the roots are
orthogonal. At most nine positive orthogonal directions fit in signature
$(9,1)$. To attain nine, take zero and eight roots in the Wilson chart:
$(-1,1,\ldots,1)/2$ and $e_j-e_0$ for $1\le j\le7$.
The roots pair to one off the diagonal. Left multiplication by $h$ in
the corresponding icosian chart doubles all squared gaps from two to four.

The reflections commute, so $X=e+\sum_{c\in S}r_c$ where $S$ records the
mirrors used an odd number of times. Height is $|S|$. All $2^9$ subsets
occur and matter for restart: at equal height, firing a mirror in just
one subset lowers one reading and raises the other. This is a finite
orbit, not attraction to a center.

By contrast, cycle through **three mutually tangent** mirrors. Each
return to a mirror follows exactly two gains of twice the firing value:
$a_{j+3}=2a_{j+2}+2a_{j+1}-a_j$, starting at $1,3,9$. The law factors
as $(x+1)(x^2-3x+1)$. Since the values grow, the dominant root $\phi^2$
contributes, and the ratio of successive lap heights tends to $\phi^6$.
Every pair alone would give only quadratic growth.

The [exact replay](../../../examples/pump_entry/hermitian_corner/bridge.rs)
uses doubled Wilson coordinates: `cargo test --locked --offline --features experimental --example pump_entry ideal_inversions`.

## A Hermitian corner has a product, not a supplied clock

Use the real octonions in [Wilson's marked basis](../leech/shell.md) and the
binary Jordan product $X\circ Y=(XY+YX)/2$ on $H_3(\mathbb O)$. Conjugation
relates the two entries at each off-diagonal slot. Three real diagonal
entries and three octonions make 27 real coordinates. Mark $E_{11}+E_{22}$
as the unit of the top-left corner, not the unit of the full algebra.
Multiplication by this idempotent is $1$ on the ten corner coordinates,
$1/2$ on the sixteen bridge coordinates, and $0$ on the third diagonal.

Write $X_{ij}(u)$ for the Hermitian pair with upper entry $u$.
Then $X_{12}(u)^2=|u|^2(E_{11}+E_{22})$. The eight-coordinate off-diagonal
space and the nine-coordinate traceless corner both discard that diagonal
sum and are not closed under the product. The full ten-coordinate corner
is closed. The trace-square norm is positive: $\operatorname{tr}(X^2)$ is the
sum of squared diagonal entries plus twice the squared lengths of the
upper entries.

**Two nine-coordinate slices.** Write $E=E_{11}+E_{22}$ and
$D=E_{11}-E_{22}$. Both $tE+X_{12}(u)$ and $tD+X_{12}(u)$ have nine real
coordinates and the same positive form,
$\operatorname{tr}(a\circ a)=2(t^2+|u|^2)$. Polarizing the square separates
them. On the common diagonal
$$(sE+X_{12}(u))\circ(tE+X_{12}(v))=(st+\langle u,v\rangle)E+X_{12}(sv+tu),$$
the spin-factor product on $\mathbb RE\oplus\mathbb R^8$ with unit $E$, so the
slice is closed. On the traceless slice $D\circ X_{12}(u)=0$, so
$$(sD+X_{12}(u))\circ(tD+X_{12}(v))=(st+\langle u,v\rangle)E.$$
Every product lies on the line of $E$, which meets the traceless slice only
at zero. Closing it takes exactly one more coordinate, $E$, and gives the
ten-coordinate corner.

Only $\langle u,v\rangle$ enters these products. Any rotation $R$ of the
eight upper coordinates, lifted as $tE+X_{12}(u)\mapsto tE+X_{12}(Ru)$, fixes
$E$ and preserves the product and the trace form, whether or not $R$
respects octonion multiplication. The quarter-turn
$i_0\mapsto i_1\mapsto-i_0$ fixes the octonion unit, yet $R(x)R(y)\ne R(xy)$
on 24 of the 64 ordered pairs of basis octonions. These products therefore
admit every rotation of $\mathbb R^8$, not only octonion automorphisms. The
traceless slice has no unit to fix: exchanging $D$ with the real upper
coordinate leaves every product unchanged, while the same exchange of $E$ on
the common diagonal does not.

The [rank-nine trace shear](observation.md#can-the-ninth-direction-be-a-hermitian-trace)
is not such a rotation. Its analogue here,
$tE+X_{12}(u)\mapsto(t+m\,u_{i_0})E+X_{12}(u)$, fixes $E$ and every upper
coordinate. Yet the image of $X_{12}(i_0)$ has trace square $2(1+m^2)$, which
is 2, 4, 10 and 20 for $m=0,\ldots,3$, and the shear also breaks the product.
An isometry of a positive form keeps every orbit on one sphere; a nontrivial
unipotent shear drifts along its fixed line without bound.

With no bridge the generated algebra stays ten-dimensional. Given any
nonzero pure bridge, multiply by $E_{11}$ or $E_{22}$ to isolate one nonzero
column entry (up to scale). Products with $X_{12}(u)$ span the opposite
slot, since multiplication by a fixed nonzero octonion, with or without
conjugation, is an invertible real-linear map. Repeat in the reverse
direction to span both slots. The bridge square supplies a nonzero
multiple of the third diagonal after subtracting the known corner
diagonal. Thus the real generated algebra is all 27 dimensions. This
argument uses only binary products; it does not associate a triple of
octonions or assert integral lattice generation.

`cargo test --features experimental --example pump_entry hermitian_corner -- --nocapture`
checks the corner products, the two nine-coordinate slices, the lifted
rotation, the unit shear and a spanning certificate using twice the
Jordan product and integer coefficients.

## One third-turn gives four complex coordinates

Mark a Coxeter step $C$ of period $h$. At ranks eight and six take the **forward third turn** $J=C^{h/3}$ to act by $\omega=e^{2\pi i/3}$. At rank eight $h=30$ and $I+C^{10}+C^{20}=0$, so $J$ fixes no nonzero vector. The lattice is torsion-free over the Eisenstein integers $\mathbb Z[\omega]$ (a nonzero scalar times its conjugate is a nonzero integer), hence free since this ring is Euclidean. Eight real coordinates become **four complex coordinates**. The tick does not change: it commutes with the imaginary unit $I_c=(2J+I)/\sqrt3$.

On this complex half, a multiplier $\zeta_{30}^k$ of $C$ satisfies $10k=10\bmod30$. Among the $E_8$ exponents this selects $1,7,13,19$, each once, including the regular eigenvalue $\zeta_{30}$. The [matrix and character checks](../../../examples/pump_entry/salem/fold.rs) verify the third-turn identity and recover those multiplicities by Fourier inversion. The identification needs more than the exponents: Springer's regular-element centralizer theorem gives the complex reflection group with the degrees of $W(E_8)$ divisible by three, namely $12,18,24,30$. This is Shephard–Todd $G_{32}$ of order $155520$ (Coxeter, *Regular Complex Polytopes*; Shephard–Todd, 1954; Springer, *Regular elements of finite reflection groups*, 1974).

Since $C^{15}=-I$, the six Eisenstein units act as powers of $A=C^5=-J^2$, multiplication by $e^{i\pi/3}$. A complex ray forgets which of its six root phases was chosen. The [integer enumeration](../../../examples/pump_entry/witting_fold.rs) partitions the 240 roots into 40 such rays and finds four mutually orthogonal ones. For the Cartan metric $g$ and Hermitian form $H(r,s)=g(r,s)+i\,g(I_c r,s)$, each ray has normalized squared overlap $1$ with itself, $0$ with twelve others and $1/3$ with the remaining twenty-seven. These readings cannot distinguish [a triangle of rays from its conjugate](#which-way-around-three-witting-rays).

**Beams need not tick together.** Given two marked roots in the same $C$-orbit, write the second as $C^d$ times the first. If they independently advance by $a,b$, their new gap is $d+b-a\bmod 30$. Nest the same rule: gaps add along the path from the representative to a leaf. Changing the representative changes the coordinate, not the leaf. The [staggered replay](../../../examples/pump_entry/orbit_fold.rs) checks four independent beams against one retained root and three relative gaps, rebasing both levels after unequal forward and backward advances. An observed root on a different orbit cannot be folded this way. No absolute epoch is stored, but the marked Coxeter step is shared structure.

A ray read locates a leaf only modulo five along that orbit. The other sixfold choice of marked phase is unnecessary for future ray reads and necessary for some signed reads. Without the phase, $r$ and $-r$ remain candidates; a marked read can reopen the distinction. `cargo test --locked --offline --features experimental --example pump_entry staggered_orbit_folds -- --nocapture` prints the relative state and event counts, not a speed comparison.

**Why these are the Witting vertices.** The four orthogonal root hexagons span $A_2^4$ of index nine in $E_8$ (Gram determinant $3^4$). Their glue is a two-dimensional ternary code in $(A_2^*/A_2)^4$. A nonzero symbol has norm $2/3$ modulo $2$, so each nonzero codeword has weight three. Up to permuting and negating coordinates the generators are $(1,1,1,0)$ and $(0,1,-1,1)$: put one word in the first form, then choose a nonzero word vanishing in its first slot and use orthogonality and a sign choice. Each occupied slot has three closest representatives. The $8\cdot3^3$ roots from these words and $4\cdot6$ axial roots give the [Eisenstein-coordinate Witting vertices](https://arxiv.org/html/1701.06512v2), up to coordinate phases.

The golden operator $K=C^6+C^{-6}$ commutes with $J$ because both are polynomials in $C$; $K$ is a sum, not a member of the cyclic group. The [cubic family](../pump/unified.md) uses the same ring in $|P+Q\omega|^2$, not the same operator: its Möbius turn acts on a projective line.

The [Hermitian comparison](observation.md#a-third-turn-clock-fits-only-the-rotating-sector)
preserves the metric and third turn on three marked lines, not four:
the remaining traceless diagonals are fixed by any such inner action.

At rank six, $I+C^4+C^8=0$ and $J=C^4$ selects $1,4,7$ modulo 12. The same centralizer construction gives degrees $6,9,12$ and the Hessian reflection group $G_{25}$. At rank seven, exponent 9 gives eigenvalue $-1$ for $C$ and $+1$ for $C^6$. That third turn has a fixed vector, so it cannot define complex coordinates on the whole lattice.

### Do the rank-12 and rank-24 lattices fold the same way?

The six units act freely on the nonzero vectors of any $\mathbb Z[\omega]$-lattice, so the minimal vectors always split into rays of six. Three such lattices share one data model, a **θ-adic tower** with $\theta=1+2\omega=\sqrt{-3}$: a ternary code read at one power of θ, with free or sum-checked digits below it. Code entries are lifted to $0,\pm1$, $z$ ranges over $\mathbb Z[\omega]^n$, and $N$ is the least nonzero $\sum|x_i|^2$.

| Lattice | Complex rank | Vectors | $N$ | Real norm |
|---|---:|---|---:|---|
| $E_8$ | 4 | $c+\theta z$, $c$ in the tetracode spanned by $(1,1,1,0)$ and $(0,1,-1,1)$ | 3 | $\tfrac23\sum\lvert x_i\rvert^2$ |
| $K_{12}$ | 6 | $m\mathbf 1+\theta c+3z$, $m\in\{0,\pm1\}$, $\sum c_i\equiv0\pmod3$ | 6 | $\tfrac23\sum\lvert x_i\rvert^2$ |
| Leech | 12 | $m\mathbf 1+\theta c+3z$, $c$ in the ternary Golay code, $\sum z_i\equiv m\pmod\theta$ | 18 | $\tfrac29\sum\lvert x_i\rvert^2$ |

The $K_{12}$ row restates $x_i\equiv x_j\pmod\theta$, $\sum x_i\equiv0\pmod3$. The Leech row and its Golay generator are taken from [Basak, §2.4 and Appendix A.1](https://arxiv.org/abs/math/0508228), after Wilson and Conway–Sloane. Real minima are 2, 4 and 4.

**Generator matrices.** Each tower is also written as an upper-triangular $\mathbb Z[\omega]$ basis. The spanning set is the tail digits and one vector per coset. The digits are $\tau e_i$ for tail $\tau$; when the digit sum is checked they are $\tau(e_i-e_n)$ and $\tau\theta e_n$. Elimination is Euclidean division: round each coordinate of $a\bar b/N(b)$, and the remainder has norm at most $\tfrac34N(b)$. The cosets are distinct modulo the digits. The index $\prod N(\text{pivot})$ equals $N(\tau)^n$, times 3 when the sum is checked, divided by the number of cosets. So the cosets are closed under addition, and the enumeration below covers the whole lattice. For the real form $(2/k)\,\mathrm{Re}\langle x,y\rangle$ on the basis $\{g,\omega g\}$, the Gram matrix is integral and even. Its determinant, by exact fraction-free elimination, equals $(3/k^2)^n$ times the squared index:

```text
            basis  index real det  even  3L* in L L/th in L* th L* = L
E8              4    3^2        1   yes       yes         no        no
K12             6    3^6      729   yes       yes        yes       yes
Leech          12   3^18        1   yes       yes         no        no
```

The column `3L* in L` tests $3L^*\subseteq L$, i.e. $3\operatorname{adj}G\equiv0\pmod{\det G}$; the last two columns are read below the third-turn. An even unimodular lattice of rank 8 is $E_8$, and one of rank 24 without roots is Leech (Conway, 1969). The $K_{12}$ row is even, rootless, 3-elementary and of determinant $3^6$. That fixes its genus: by Milgram's formula, signature 12 leaves one discriminant form on $(\mathbb Z/3)^6$. Scharlau and Venkov found ten classes in that genus, and only the Coxeter–Todd lattice has no roots; [Elkies’s notes](https://people.math.harvard.edu/~elkies/M272.19/index.html) outline an independent proof of uniqueness. The three rows are therefore $E_8$, $K_{12}$ and Leech, given those cited classifications.

The [enumeration](../../../examples/eisenstein_rays.rs) visits every coset, prunes digits by the remaining norm, and keeps for each minimal vector the least of its six unit multiples. Overlap is $|\langle u,v\rangle|^2/N^2$ with $\langle u,v\rangle=\sum\bar u_iv_i$; each row counts every ray, the ray itself included, and is computed for **all** ray pairs:

```text
       rank  min  vectors   rays  orbit  overlap spectrum per ray
E8        4    3      240     40      6  1: 1, 1/3: 27, 0: 12 (every ray alike)
K12       6    6      756    126      6  1: 1, 1/4: 80, 0: 45 (every ray alike)
Leech    12   18   196560  32760      6  1: 1, 1/3: 891, 1/4: 2816, 1/12: 20736, 0: 8316 (every ray alike)
```

**The fold carries over; the spectrum does not.** All three lattices have six minimal vectors per ray and a uniform overlap spectrum. The self-overlap contributes one entry of $1$ per row. Among **distinct** rays, $E_8$ has one positive squared overlap, $1/3$, and $K_{12}$ has one, $1/4$. Leech has three: $1/12$, $1/4$ and $1/3$. A Witting read that distinguishes only orthogonality from $1/3$ therefore loses information at rank 24.

**A cross-check from the printed counts.** For these positive bins, the Eisenstein inner product is determined up to a unit by its squared norm: the norms $27$, $81$, $108$ and $324$ use only the inert prime $2$ and the ramified prime above $3$. Over the six phases of the other ray, a fixed Leech minimal vector then has real inner products $2,0,-2,-2,0,2$ at overlap $1/3$; $2,1,-1,-2,-1,1$ at $1/4$; $1,0,-1,-1,0,1$ at $1/12$; and $4,2,-2,-4,-2,2$ with its own ray. That gives $2+2\cdot891+2816=4600$ vectors at inner product 2, $2\cdot2816+2\cdot20736=47104$ at 1 and $2\cdot891+2\cdot20736+6\cdot8316=93150$ at 0, the classical distribution of Leech minimal vectors around one of them. `leech_real_inner_products_are_the_kissing_distribution` counts these real inner products directly from one vector.

**A third-turn inside Leech.** A coordinate permutation that maps the Golay code to itself fixes $m\mathbf 1$ and $\sum z_i$, so it maps the Leech lattice of the table to itself. Among the order-three permutations of the twelve coordinates, 440 of cycle type $1^33^3$ preserve the code and none of type $3^4$ does. A $1^33^3$ turn fixes six complex directions: its three fixed coordinates and one diagonal per three-cycle, real rank 12. All 440 fix the same counts as the $K_{12}$ row, 756 minimal vectors in 126 rays of six. Their Hermitian fold differs:

```text
1^3 3^3    6   18      756    126      6  2 row classes:
                                         108 rays: 1: 1, 1/3: 27, 1/4: 26, 1/12: 54, 0: 18
                                          18 rays: 1: 1, 1/4: 80, 0: 45
```

Eighteen rays read exactly the $K_{12}$ row. The other 108 see three nonzero levels between distinct rays. The real inner products agree anyway: from every one of the 756 fixed vectors, as from every $K_{12}$ minimal vector, there are 82 others at inner product 2, 160 at 1 and 270 at 0. Counts and real inner products therefore cannot tell this fixed part from $K_{12}$; the complex overlaps can.

**It is $K_{12}$ with a second complex structure.** The same elimination finds the fixed sublattice as the kernel of $x\mapsto x_{\sigma(i)}-x_i$ on the Leech generator rows. Use one coordinate per orbit, with Hermitian weight 3 on each three-cycle.

Independently, every turn fixes 27 Golay words: the code digit must be constant on each cycle. Each has three distinct lifts, one per $m$; reducing first modulo $\theta$ recovers $m$, and then reducing $(x-m\mathbf1)/\theta$ modulo $\theta$ recovers the code word. A singleton coordinate can supply any residue of $\sum z_i\bmod\theta$ (a three-cycle contributes zero), so all 81 cosets occur. The sum-checked tail has index $3\cdot9^6$ in the six Eisenstein orbit coordinates. The example checks the resulting index $(3\cdot9^6)/81=3^9$ against the kernel basis for all 440 turns.

```text
First turn: 27 fixed Golay words, 81 cosets of the sum-checked tail.
fixed sublattice and the span of its minimal vectors, every turn alike:
            basis  index real det  even  3L* in L L/th in L* th L* = L
fixed           6    3^9      729   yes       yes         no        no
its minima      6    3^9      729   yes       yes         no        no
```

It is even, 3-elementary, of determinant $3^6$ and real rank 12. It lies inside Leech, so it has no roots. The genus argument above makes it the Coxeter–Todd lattice, and its 756 minimal vectors span it. Multiplication by $\omega$ commutes with the permutation, so it restricts to a fixed-point-free third-turn of this copy of $K_{12}$. That structure is not the table row's. Both structures are read with the same real form, and $\langle x,y\rangle$ is recovered from $\mathrm{Re}\langle x,y\rangle$ and $\mathrm{Re}\langle\omega x,y\rangle$. An isometry intertwining the two structures, or one with the other's inverse, would therefore preserve every $|\langle u,v\rangle|^2$. Yet one structure has a single ray class and the other has two. $K_{12}$ thus carries at least two inequivalent Eisenstein structures with the same minimal vectors and the same real inner products.

**The scale flip tells the two structures apart.** Multiplication by $\theta=1+2\omega$ is a quarter turn in each complex coordinate followed by a stretch of $\sqrt3$. In the tower it is one level down: $L\supset\theta L\supset3L$. For a lattice of complex rank $n$ with $\det L=3^n$, the question is whether $\theta L^*=L$: whether the dual is the lattice itself, turned and shrunk by one level. Writing $\langle x,y\rangle=P+Q\omega$, we have $\theta^{-1}=-\theta/3$ and $2\,\mathrm{Re}(\theta^{-1}\langle x,y\rangle)=Q$. Thus $\theta^{-1}L\subseteq L^*$ exactly when $Q/k$ is integral on every pair of real basis vectors. Test it while computing the ordinary pairing $(2P-Q)/k$. Both lattices then have determinant $3^{-n}$, so containment is equality. $E_8$ and Leech are controls: their determinant is 1, not $3^n$, and both fail containment. The tower's $K_{12}$ passes: $\theta K_{12}^*=K_{12}$. The fixed sublattice, read with Leech's $\omega$, fails containment for all 440 turns. Its real lattice is the same, so the failure belongs to the structure: no element $\pm\omega^j\theta$ of that $\mathbb Z[\omega]$ carries the dual onto the lattice. That separates the two structures with one Gram pass and no ray enumeration. It also separates either one from the other's conjugate, since $\bar\theta=-\theta$. The real lattice is still 3-modular through the tower structure's $\theta$.

`cargo run --locked --offline --release --example eisenstein_rays` prints all four tables in about seven seconds. Nearly all of that is the all-pairs Leech row, 537 million Hermitian products. `cargo test --locked --offline --release --example eisenstein_rays` checks, in about a second:
- the Golay weights $1,264,440,24$;
- the counts and orbits of all three lattices;
- the $E_8$ and $K_{12}$ spectra against a term-by-term product, and two Leech rows;
- the real tallies;
- the generator matrices and the scale flip $\theta L^*=L$;
- the 440 turns, the two fixed row classes, and the fixed sublattice's invariants and independently counted index.

## Which way around three Witting rays?

The Witting realization uses four complex coordinates (eight real ones). Its 240 vertices represent 40 rays, six phase choices apiece. From [Vlasov, eq. (2)](https://arxiv.org/html/2208.13644v1#S2.E2), take $\omega=e^{2\pi i/3}$ and the unit representatives $a=(0,1,0,0)$, $b=(0,1,-1,1)/\sqrt3$, $c=(0,1,-\omega,1)/\sqrt3$. Every pair has squared overlap $1/3$. These three intensities cannot distinguish the triangle from its complex conjugate.

**Readout.** With the inner product conjugate-linear in the first slot and $P_v=vv^\dagger$, the ordered product is
$$B=\operatorname{Tr}(P_aP_bP_c)=\langle a,b\rangle\langle b,c\rangle\langle c,a\rangle=(2+\omega)/9.$$
Its phase is $+30^\circ$. Rephasing any representative contributes opposite phases on its two incident edges, which cancel. Reversing the order or conjugating all three rays gives $\bar B$, of phase $-30^\circ$. An orthogonal edge gives $B=0$: no phase, not a zero-degree turn. The [exact Rust witness](../../../examples/phase_leftovers.rs) checks all $6^3$ independent vertex rephasings. The formula is valid for arbitrary unit phases. It needs the complex overlaps in a common space, not three intensities from unrelated sensors.

**GA distinction.** For unit representatives with Gram matrix $G$, $\|a\wedge b\wedge c\|^2=\det G=1-\sum_{\rm edges}|\langle u,v\rangle|^2+2\operatorname{Re}B=1/3$. Its magnitude is unchanged in the mirror; the loop phase is not. Neither is the Euclidean oriented area of a triangle of points, $\tfrac12(b-a)\wedge(c-a)$, which depends on the representatives. In the real plastic clock $T(x,y,z)=(y,z,x+y)$, $\det T=1$ fixes the signed **three-volume** while its faces can change area.

### The Möbius–Kantor polygon: same intensities, zero three-volume

In the [coordinate table for the complex polygon $3\{3\}3$](https://en.wikipedia.org/wiki/M%C3%B6bius%E2%80%93Kantor_polygon#Coordinates), subtract the centroid $(0,-1/2,1/2)$ **before** taking rays. The eight centered vertices are four antipodal pairs. Take the representatives
$$v_k=(\omega^k,-1/2,-1/2)\quad(k=0,1,2),\qquad w=(0,i\sqrt3/2,i\sqrt3/2).$$
All have squared norm $3/2$ and lie in the complex two-plane $y=z$. For $v_0,v_1,v_2$ in that order, each forward cyclic inner product is $\omega+1/2=i\sqrt3/2$ before normalization. The normalized product is therefore $B=(i/\sqrt3)^3=-i/(3\sqrt3)$: phase $-90^\circ$, or $+90^\circ$ in reverse.

Every distinct pair, including those with $w$, has normalized intensity $1/3$. Every triple has $\det G=0$ because it lies in a complex two-plane. In the Gram formula above the three intensities already sum to one, so $\operatorname{Re}B=0$. This forces a quarter-turn phase but **does not fix its sign**; the ordered coordinates do. Witting's example has the same three intensities, phase $+30^\circ$ and $\det G=1/3$. The [integer checks](../../../examples/phase_leftovers.rs) compare all six pairs and four unordered triples of the smaller polygon, with each traversal reversed.

Run `cargo run --example phase_leftovers` for the two ordered triangles, their reversals and the orthogonal-edge control. The last table prints exact intensity and Gram fractions; only the angle display uses floating point.

This loop belongs to a triangle of **rays** on the projective line. It is not an affine three-vertex edge of the polygon: sign-paired vertices have already been identified. Its phase measures neither the Euclidean area of such an edge nor a quantity specified by the incidence graph alone.

Keeping the eight vertices instead gives the [Möbius–Kantor incidence and reflection group](../mobius-kantor.md): the last collinearity forces the sixth-turn factor of the plastic quintic, and the group permutes four real antipodal axes.

## What stays the same when the long arm gets one more node?

Each node holds a signed integer. Adding a node is not a tick: leave every old number where it is and put zero in the new tip. In the [reflection code](../../../src/experimental/reflections.rs) the branch leaf is stored last, so **insert** the zero just before it rather than appending after it. The Cartan reading is twice the sum of the squares minus twice the sum of the products across edges. The only new terms are the square of zero and the old tip times zero. The reading, and likewise every bilinear pairing between old states, stays exactly the same. Thus on Lorentzian rungs even a nonzero real direction of zero squared length stays null: its ray on the old sphere embeds into the new one.

A tick, by contrast, **updates** the numbers. A simple reflection replaces one number by the sum of its neighbors minus itself. Applied to any old node it gives the same answer as before when the new tip is zero. But a full two-color tick updates the new tip too. For example, grow rank 11 to 12 with a 1 at old chain tip 9. Reflect the even chain nodes first: the new node 10 reads its neighbor's 1 and becomes $1-0=1$. It stays 1 through the odd half of the tick. Ticking the shorter arm first and then adding the node leaves it 0. Preserving the form is not preserving the old subspace under the tick.

**How much arm is enough?** Nodes of one color are never neighbors, so a half-tick can extend the nonzero support by at most one edge. The inverse uses the same reflections in the opposite color order and has the same bound. For a state supported on an old rung and a horizon of $h$ ticks either way, add $2h$ zero nodes beyond its old long tip. By induction on half-ticks, before each update any omitted neighbor is still zero; the full result, padded by zeros, agrees with every longer arm. This gives one reversible evolution on the union of finitely supported integer states, computed exactly on a finite rung for each finite horizon.

Replay: `cargo test --locked --offline --features experimental --lib star_stack`.

## What can a clock on the larger lattice do?

Conway's chamber in $II_{25,1}$ has infinitely many simple reflections, indexed by Leech vectors; see [Conway, *The automorphism group of the 26-dimensional even unimodular Lorentzian lattice*](https://doi.org/10.1016/0021-8693(83)90025-X) and Conway–Sloane, Chs. 26–27. There are many ticks one can **choose**: in $\Lambda_{24}\oplus U$, every isometry of Leech extends by the identity on $U$.

**Exact checks:** `cargo test --locked --offline --features experimental --example pump_entry lattice_ladder` checks the rank-ten Gram matrix, the primitive null vector and [all 14,400 ordered products of the 120 units](../../../examples/pump_entry/icosian/units.rs). These finite checks are not independent proofs of either classification theorem or of the identification of the null quotient.
