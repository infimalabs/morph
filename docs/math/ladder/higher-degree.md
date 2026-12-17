# Which tree stretches occur in degree three and higher?

A tree's [stretch](trees.md) is the spectral radius of its Coxeter element, not just any root of the Coxeter polynomial. Beyond the [quadratic case](quadratic.md), the [cubic stretches](#which-cubic-units-are-stretches) are exactly the largest roots of $x^3-tx^2+sx-1$ for integers $0<s<t$ with $s^2\ge4t$. Two-coloring gives [lower bounds on tree size in higher degrees](#how-many-nodes-does-a-higher-degree-need). The sections on [reciprocal quartics](#which-reciprocal-quartics-are-tree-stretches), [nonreciprocal quartics](#which-nonreciprocal-quartic-units-are-stretches), [sextic Salem numbers](#which-sextic-salem-numbers-are-tree-stretches) and [odd polygons](#which-odd-polygons-give-a-tree-stretch) distinguish tree constructions from exclusions and open cases.

**Reading the trace.** “Through trace $T$” means that the stretch and its algebraic conjugates sum to at most $T$. By Viète’s formula, a stretch with monic minimal polynomial $x^d+c_{d-1}x^{d-1}+\cdots+c_0$ has trace $-c_{d-1}$. Use the minimal polynomial, not the whole Coxeter polynomial: on the [five-leaf star](quadratic.md#which-quadratic-numbers-occur), the stretch has minimal polynomial $x^2-3x+1$ and trace $3$. The whole matrix has characteristic polynomial $(x+1)^4(x^2-3x+1)$ and trace $3-4=-1$. The census compares $T$ with $3$, not with the matrix trace, the stretch itself, or the number of vertices.

## Which censuses are complete?

- [Reciprocal quartics](#which-reciprocal-quartics-are-tree-stretches): every degree-four Salem number has a tree.
- [Nonreciprocal quartics](#which-nonreciprocal-quartic-units-are-stretches): all 298 candidates through trace 16 and 283 of 286 at traces 17 and 18 have witnesses. The remaining laws $(17,24,10)$, $(18,46,17)$ and $(18,52,17)$ have [exclusions for restricted families](#quartic-obstructions-for-the-three-open-laws), not arbitrary trees.
- [Sextic Salem numbers](#which-sextic-salem-numbers-are-tree-stretches): all 6,096 through trace 12 have a tree.

## How is a tree certified for a hub law?

Use the [hub certificate](certificate.md) to check that a proposed root is the largest eigenvalue of $A^2$. The constructions below supply candidate trees; their ranges are summarized in the [census](#which-censuses-are-complete).

## Can a stretch be cubic?

**Yes. The smallest tree with a cubic stretch has 18 nodes, and no other tree of that size has one.**

The quadratic argument starts the same way. If a cubic $\lambda>1$ is a root, so is $1/\lambda$, so $\lambda$ is a unit. A nonreal conjugate pair would lie on the unit circle, making the norm $\lambda$ itself rather than $\pm1$. So all three conjugates are real, hence positive, and the norm is $+1$. A cubic is never reciprocal, since an odd set of roots closed under $x\mapsto1/x$ contains $\pm1$. So the Coxeter polynomial carries the minimal polynomial $p$ and its monic reversal $\tilde p$: six roots off the circle in three pairs $\lambda^{\pm1}$. Each pair has $\mu^2-2=\lambda+1/\lambda>2$, so the tree has at least three adjacency eigenvalues above 2, and $\lambda$ exceeds the inverse of each conjugate.

**The witness.** Put three hubs of degrees 5, 6 and 6 in a row, the middle hub sharing one neighbor with each end hub, and make every other node a leaf: 13 leaves, 18 nodes. On the hubs' color class, $A^2$ has the hub degrees on the diagonal and a 1 for each shared neighbor. So the nonzero squared eigenvalues are the roots of

$$\det\begin{pmatrix}y-5&-1&0\\-1&y-6&-1\\0&-1&y-6\end{pmatrix}=y^3-17y^2+94y-169.$$

Substituting $y=\lambda+1/\lambda+2$ and clearing $\lambda^3$ gives the Coxeter polynomial $(x+1)^{12}\,p\,\tilde p$, with $p=x^3-6x^2+5x-1$ and $\tilde p=x^3-5x^2+6x-1$. The roots of $\tilde p$ are positive, so each lies below its trace 5, and $p(5)=-1$. So the stretch is the root of $p$ near 5.0489. It is $\sigma^2$, where $\sigma=1+2\cos(2\pi/7)\approx2.2470$ is the ratio of the regular heptagon's long diagonal to its side: $p(x^2)=(x^3-2x^2-x+1)(x^3+2x^2-x-1)$, and $\sigma$ is the root of the first factor. Likewise $\phi^2$, the stretch of trace 3, is the square of the pentagon's diagonal ratio.

**Nothing smaller.** A tree on $n$ nodes has at most $\lfloor n/6\rfloor$ adjacency eigenvalues above 2. No tree on five nodes or fewer has any: the largest radius among them is the star $K_{1,4}$'s, exactly 2. In a larger tree, pick any root and take a deepest node $v$ whose branch, $v$ with everything below it, has at least six nodes. Every branch below $v$ has at most five nodes, so removing $v$ leaves those and one tree on at most $n-6$ nodes. Removing a node lowers the count by at most one, by interlacing, so induction gives the bound. A Coxeter polynomial with $k$ root pairs off the circle therefore needs $6k$ nodes, and a cubic stretch needs 18.

**No other at 18.** With three such eigenvalues on 18 nodes every step is tight: the branch at $v$ has exactly six nodes, and the rest is a 12-node tree with two, which splits the same way. So every such tree starts from one of the two six-node trees with an eigenvalue above 2 and hangs a six-node tree from it by one edge, twice. The replay builds them all and counts exactly: a tree's characteristic polynomial is its matching polynomial, whose part in $x^2$ has real roots, so Descartes' rule on that part shifted by 4 gives the count. 131 trees have three. For each, the replay reads the crate's Coxeter polynomial and its residual factor, the product of its noncyclotomic factors. A cubic stretch puts all six roots off the circle into $p\,\tilde p$, and a factor with no root off the circle is cyclotomic, so the residual must be $p\,\tilde p$ itself. Matching the $x^5$ coefficient leaves one integer to try per trace. Only the tree above passes.

A second replay grows every unlabeled tree through 18 nodes, 123867 at 18. It finds the bound at every size and, at 6, 12 and 18 nodes, the same trees attaining it.

**Hubs in a row** with every degree up to 60 give exactly three cubic stretches:

- the witness, with hub degrees 5, 6, 6;
- hub degrees 5, 6, 9, with $p=x^3-8x^2+6x-1$;
- hub degrees 5, 10, 6, with $p=x^3-9x^2+6x-1$.

Each stretch is a root of $p$, by the same trace bound. Larger trees carry [infinitely many others](#which-cubic-units-are-stretches).

Replay `cargo test --locked --offline --features experimental --lib a_cubic_stretch`. It checks in exact integer arithmetic:

- the 131 trees built from six-node trees, and their eigenvalue counts;
- the Coxeter polynomial, residual factor and turns of the witness;
- the hub-row scan;
- the trace bounds;
- the factorization of $p(x^2)$.

The comparison against every tree is `cargo test --release --locked --offline --features experimental --lib every_tree_through_eighteen -- --ignored`. It is left out of the default run for its cost.

## Which cubic units are stretches?

**Every one that could be. For integers $0<s<t$ with $s^2\ge4t$ the top root of $x^3-tx^2+sx-1$ is a tree stretch, and no other cubic number is one.**

**The candidates.** By the last section, a cubic stretch $\lambda$ is the top root of $p=x^3-tx^2+sx-1$ with three positive roots, and it exceeds the inverse of each conjugate. The roots multiply to 1, so the largest times the smallest is the inverse of the middle one. Exceeding the inverses therefore means the middle root lies below 1, that is $p(1)=s-t<0$. Three positive roots force $s>0$, and once $s>0$ the signs of $p$ alternate, so no real root is negative: three positive roots then mean exactly a positive discriminant $18ts-4t^3+t^2s^2-4s^3-27$. Neither $1$ nor $-1$ is a root, so $p$ is irreducible and its top root is cubic.

For integers $0<s<t$ the discriminant is positive exactly when $s^2\ge4t$. It equals $(s^2-4t)(t^2-4s)+2ts-27$, and $t^2\ge4s$. If $s^2\ge4t$ then $s\ge5$ and $t\ge6$, so it is positive. If $s^2<4t$ it is at most $(s+2)^2-(t-s)^2-31$, which is positive only for $t\le2s+1$; then $s^2<8s+4$, so $s\le8$ and $t\le17$, and none of those pairs has a positive discriminant. Through $t=12$ that leaves 19 pairs $(t,s)$: (6,5), (7,6), (8,6), (8,7), (9,6), (9,7), (9,8), (10,7), (10,8), (10,9), (11,7), (11,8), (11,9), (11,10), (12,7), (12,8), (12,9), (12,10) and (12,11). Through $t=20$ it leaves 83.

**Hubs and connectors.** Either color class of a tree can serve as hubs. Every other node is then a leaf on one hub or a connector joining two or more, and the connectors form a hypertree on the hubs. On the hubs, $A^2$ is the matrix $M$ with the hub degrees on the diagonal and a 1 for each pair of hubs sharing a connector, so the squared spectral radius is $M$'s top eigenvalue. The stretch is the top root of $p$ exactly when that eigenvalue is the top root of

$$g(y)=y^3-(t+s+6)y^2+(ts+5t+5s+9)y-(t+s+2)^2,$$

whose roots are $\lambda+1/\lambda+2$ over the roots of $p$. Each degree is at most the top eigenvalue, so a fixed number of hubs leaves finitely many trees.

**A tree for every pair.** The same cubic is a product less a square,

$$g(y)=(y-4)(y-s-1)(y-t-1)-(t-s)^2.$$

So $g$ is negative up to 4 and at $s+1$ and $t+1$, its roots lie above 4, and the top one lies above $t+1$. Write $c=t-s$ and let $s\ge5$, as $s^2\ge4t$ requires. At the middle integer $\lfloor(s+5)/2\rfloor$ between 4 and $s+1$, $g$ is $k^2(k+c)-c^2$ when $s=2k+3$ and $k(k+1)(k+1+c)-c^2$ when $s=2k+4$. Each is positive at $c=0$ and turns negative once as $c$ grows. The first is $2k-1$ at $c=k^2+k-1$ and $-k^2$ at $c=k^2+k$; the second is $k$ at $c=k^2+2k$ and $-(k+1)^2$ at $c=(k+1)^2$. And $s^2\ge4t$ reads $c\le k^2+k-1$ in the first case and $c\le k^2+2k$ in the second. So $g$ is positive at that integer exactly when $s^2\ge4t$.

Take such a pair and let $e$ be the largest integer up to $s$ with $g(e)>0$. Then $g(e+1)<0$, because $g$'s roots are cubic and no integer is one. Build the tree around a center hub of degree $a=t+s+5-2e$, with $m_1=g(e)$ hubs of level $e$ and $m_2=-g(e+1)$ hubs of level $e+1$. A hub of level $\ell$ shares one connector with the center and $k-1$ hubs of its own level, $k\le\ell$, and has degree $\ell-k+1$.

Weigh the center by $(y-e)(y-e-1)$, each hub of level $e$ by $y-e-1$ and each hub of level $e+1$ by $y-e$. At a hub of level $\ell$, $M$ returns $\ell$ times the hub's weight plus the center's, which is $y$ times the hub's weight. At the center, $M$ returns $y$ times the center's weight less

$$(y-a)(y-e)(y-e-1)-m_1(y-e-1)-m_2(y-e).$$

That monic cubic agrees with $g$ at $e$, at $e+1$ and in its $y^2$ coefficient, so it is $g$. At $g$'s top root the weights are therefore an eigenvector of $M$, and all are positive, since that root exceeds $t+1>e+1$. A positive eigenvector of a nonnegative matrix belongs to its top eigenvalue (Perron and Frobenius). So $g$'s top root is the tree's squared spectral radius.

The weights also certify the polynomial factors, without expanding the tree's Coxeter polynomial. The radius law $g$ is irreducible: $y=x+2+1/x$ lies in the cubic field of a root $x$ of $p$ and cannot be rational, since then $x$ would satisfy a quadratic over $\mathbb Q$. At each conjugate root of $g$, the same row identities hold and the center weight, a monic quadratic, cannot vanish. Thus every root of $g$ is an eigenvalue of $M$. Two-coloring lifts each to both solutions of $x+2+1/x=y$, so $p$ and its monic reversal both divide the Coxeter polynomial. This holds even when its coefficients exceed the library's integer range.

The center has room. Let $y_1<y_2<y_3$ be $g$'s roots and $f=y_2-e$, between 0 and 1. Then $m_1=(e-y_1)\,f\,(y_3-e)<e\,f\,(y_3-e)$ and $m_2<(e+1)(1-f)(y_3-e-1)$, so $m_1/e+m_2/(e+1)<y_3-e-1+f=a-y_1<a-4$. Packed $\ell$ to a connector, the hubs need fewer than $a-2$ connectors, and the center keeps at least three leaves.

**Any degree.** Nothing in the weights uses that $g$ is cubic. Take a monic integer $g$ of degree $d$, integer levels $0<\ell_1<\dots<\ell_{d-1}$, $m_i$ hubs of level $\ell_i$ and a center of degree $a$. Weigh the center by $\prod_j(y-\ell_j)$ and each hub of level $\ell_i$ by $\prod_{j\ne i}(y-\ell_j)$. Every hub row holds as before, and the center's row falls short by

$$(y-a)\prod_j(y-\ell_j)-\sum_i m_i\prod_{j\ne i}(y-\ell_j).$$

That is $g$ exactly when $m_i=-g(\ell_i)/\prod_{j\ne i}(\ell_i-\ell_j)$ and $a$ is the sum of $g$'s roots less $\sum_j\ell_j$: it is then monic, has $g$'s second coefficient and agrees with $g$ at every level. Positive $m_i$ make $g$ alternate in sign along the levels, negative at the highest, so $g$ has $d$ simple real roots and exactly one above $\ell_{d-1}$, where every weight is positive. That root is the tree's squared spectral radius whenever the center has room for its $\sum_i\lceil m_i/\ell_i\rceil$ connectors. The cubic tree is the case $(\ell_1,\ell_2)=(e,e+1)$, the [reciprocal quartics](#which-reciprocal-quartics-are-tree-stretches) use one level, and a quadratic stretch uses none: its tree is the star.

[`StretchTree::from_levels(law, levels)`](../../../src/experimental/star/witness.rs) builds the level tree from $g$'s ascending coefficients and the levels in checked integers, or names the first failing condition: the degree, the levels, a count $m_i$ that is not a positive integer, the center's room, or an integer limit. `StretchTree::cubic(t, s)` is its case at $(e,e+1)$ for admissible `u32` coefficients; `StretchTree::quadratic(t)` produces the star with $t+2$ leaves for $t\ge3$, not a tree of prescribed maximum degree. Both return `None` for inadmissible inputs or a vertex count that will not fit in `usize`. Check `node_count()` against the drawing budget, then consume as much of `edges()` as needed. The construction does not promise the smallest tree.

So every pair is a stretch. Where $2s\ge t+4$ the level is $e=s$: a center of degree $c+5$, with $(c+1)s-(c+2)^2$ hubs of level $s$ and $c^2$ of level $s+1$. At (6,5) that is the 18-node witness. At (7,6) it is a center of degree 6 sharing one connector with a hub of degree 7 and another with three hubs of degree 4, on 26 nodes. Through trace 20 it covers 64 of the 83 pairs. The other 19:

| $(t,s)$ | $e$ | $a$ | $m_1$ | $m_2$ | nodes |
|---|---|---|---|---|---|
| (9, 6) | 5 | 10 | 1 | 1 | 22 |
| (11, 7) | 6 | 11 | 8 | 1 | 35 |
| (12, 7) | 6 | 12 | 3 | 7 | 32 |
| (13, 8) | 7 | 12 | 17 | 1 | 50 |
| (14, 8) | 7 | 13 | 12 | 8 | 44 |
| (15, 8) | 7 | 14 | 5 | 17 | 54 |
| (15, 9) | 8 | 13 | 28 | 1 | 67 |
| (16, 8) | 6 | 17 | 2 | 4 | 44 |
| (16, 9) | 8 | 14 | 23 | 9 | 54 |
| (17, 9) | 8 | 15 | 16 | 19 | 59 |
| (17, 10) | 9 | 14 | 41 | 1 | 86 |
| (18, 9) | 8 | 16 | 7 | 31 | 82 |
| (18, 10) | 9 | 15 | 36 | 10 | 62 |
| (19, 9) | 7 | 19 | 17 | 4 | 69 |
| (19, 10) | 9 | 16 | 29 | 21 | 90 |
| (19, 11) | 10 | 15 | 56 | 1 | 107 |
| (20, 9) | 7 | 20 | 5 | 17 | 60 |
| (20, 10) | 9 | 17 | 20 | 34 | 110 |
| (20, 11) | 10 | 16 | 51 | 11 | 88 |

The node counts pack each level's hubs $\ell$ to a connector while they last. A full connector is then a node with $\ell$ leaves.

**A search for smaller trees** takes every hypertree on three to seven hubs, 2, 4, 9, 22 and 59 of them as [OEIS A035053](https://oeis.org/A035053) counts. It considers degrees up to $g$'s top root, in sorted order among hubs whose exchange preserves the connectors. The characteristic polynomial of $M$ is affine in each degree, as is its remainder modulo $g$. With just $x,y$ left, the remainder is $a+xb+y(c+xe)$. Eliminating $y$ between two coordinates gives a polynomial of degree at most two in $x$. Its integer roots are the only candidates unless all such polynomials vanish identically; then every admissible $x$ is tried. In either case every coordinate must agree on $y$. Each solution is checked in integers: $g$ must divide the characteristic polynomial, and bisection by dyadic rationals with Descartes counts decides whether $g$'s top root is $M$'s top eigenvalue. One or two hubs give eigenvalues of degree at most two. So the search covers every tree with a color class of at most seven nodes. It finds trees for 17 of the 19 pairs through trace 12:

| $(t,s)$ | nodes | hub degrees | connectors |
|---|---|---|---|
| (6, 5) | 18 | 6, 5, 6 | {1,2} {1,3} |
| (7, 6) | 26 | 5, 7, 6, 7 | {1,2} {1,3} {2,4} |
| (8, 6) | 21 | 6, 5, 9 | {1,2} {1,3} |
| (8, 7) | 30 | 6, 8, 3, 3, 3, 3, 3 | {1,2} {1,3,4,5,6,7} |
| (9, 6) | 22 | 10, 5, 6 | {1,2} {1,3} |
| (9, 7) | 29 | 6, 10, 4, 4, 4 | {1,2} {1,3,4,5} |
| (9, 8) | 42 | 9, 5, 9, 6, 6, 6 | {1,2} {1,3} {2,4,5,6} |
| (10, 7) | 33 | 5, 4, 11, 4, 4, 4 | {1,2,3} {1,4,5,6} |
| (10, 8) | 25 | 10, 9, 1, 1, 1, 1, 1 | {1,2} {1,3,4,5,6,7} |
| (10, 9) | 50 | 10, 5, 10, 6, 6, 6, 6 | {1,2} {1,3} {2,4,5,6,7} |
| (11, 7) | 33 | 6, 12, 6, 4, 4 | {1,2} {1,3} {2,4,5} |
| (11, 8) | 42 | 6, 8, 4, 4, 4, 4, 11 | {1,2} {1,3,4,5,6,7} |
| (11, 9) | 39 | 9, 9, 3, 3, 3, 11 | {1,2} {1,3,4,5,6} |
| (12, 7) | 52 | 6, 5, 5, 5, 10, 10, 10 | {1,2} {1,3,4,5,6,7} |
| (12, 8) | 38 | 6, 5, 5, 8, 13 | {1,2,3} {1,4,5} |
| (12, 9) | 59 | 6, 7, 7, 9, 5, 12, 12 | {1,2} {3,4} {1,3,5} {1,6,7} |
| (12, 10) | 55 | 5, 6, 7, 13, 11, 12 | {1,2} {3,4} {1,3,5} {5,6} |

Connectors are sets of hubs, numbered in the order of the degrees; a hub of degree 1 is a leaf on its connector. Each node count is the fewest among trees with a color class of at most seven nodes; for $(6,5)$ and $(8,6)$ it is also the unrestricted minimum. No such small color class carries $(11,10)$ or $(12,11)$. Larger color classes can use fewer nodes: the level trees above give 30, 26, 32, 32 and 52 at $(9,8),(10,9),(11,8),(12,7),(12,9)$, and 38 and 50 at $(11,10),(12,11)$.

**The next cubic after 18 nodes.** No tree on 19 or 20 nodes has cubic stretch. At 21 nodes exactly one does: the $(8,6)$ row, with hubs of degrees 5, 6 and 9 in that order, consecutive hubs sharing one neighbor. This list is up to isomorphism, with no restriction on either color class. To exhaust it, root each tree at a centroid: every branch then has at most ten vertices. Enumerating multisets of all rooted branches of the required total size gives 317955, 1081186 and 2144505 centroid readings, respectively; a tree with two inequivalent centroids is read twice and counted once by its canonical shape.

Only three candidate pairs need testing. For a bipartite tree on $n$ nodes the squares of its positive adjacency eigenvalues sum to $n-1$, half of $\operatorname{tr} A^2$. The three roots of $g$ alone use $t+s+6$ of that sum. With $n\le21$, the coefficient criterion leaves only $(6,5),(7,6),(8,6)$. If $g$ occurs, $g(25)$ divides $\det(5I-A)$; evaluating at one integer rejects candidates but does not certify a hit. For each survivor, divide the matching-derived Coxeter polynomial by $p$ times its monic reversal. A hit accounts for all three adjacency eigenvalues above 2 by the six-node bound. The hub matrix of the 21-node witness is the path with diagonal $(5,6,9)$ and unit off-diagonals; its characteristic polynomial is $g$. The replay also checks the full law independently against the Cartan matrix: `cargo test --locked --offline --features experimental --lib cubic_trees_through_twenty_one_nodes`.

**A family for $s=t-1$.** The rows (6,5), (7,6), (9,8) and (10,9) share one shape. Take hubs of degree $t$, 5 and $t$, the first sharing a neighbor with each of the others, and $t-6$ hubs of degree 6 sharing one neighbor with the hub of degree 5: $8t-30$ nodes, the 18-node witness at $t=6$. For $t\ge7$, vectors on the hubs of degree 6 summing to zero have eigenvalue 5. The rest of $M$ acts on the other three hubs and the sum of the degree-6 hubs, and for $s=t-1$ its characteristic polynomial is $g\cdot(y-t+1)$. Since $p(t-1)=-1<0$, the stretch exceeds $t-1$, so $g$'s top root exceeds $t+1$, above both $t-1$ and 5. So for every $t\ge6$ the top root of $x^3-tx^2+(t-1)x-1$ is a stretch on these $8t-30$ nodes too. At $t=11$ and $12$ the family has 8 and 9 hubs, beyond the search, with 58 and 66 nodes.

The family's pairs meet the conditions at every trace: $(t-1)^2\ge4t$ from $t=6$ on.

Replay `cargo test --locked --offline --features experimental --test cubic_stretches`. It checks in exact integer arithmetic:

- the 19 pairs, their sign counts, and $g$ against $p\,\tilde p$;
- for all $0<s<t\le100$: the discriminant's two forms, its sign against $s^2\ge4t$ and the bound that leaves $t\le17$; $g$'s product form and its sign at the middle integer; and for each pair the center's cubic against $g$, the one root above $t+1$, the connector count, and the library's level tree on $(e,e+1)$ against `StretchTree::cubic`;
- each of the 83 trees through trace 20 by the branch certificate, the table of 19, the node counts set against the search's, and for the 18 trees of at most 50 nodes the crate's Coxeter polynomial divided by $p$ and $\tilde p$;
- each tree of the search table and the family through $t=12$: the branch certificate and the crate's Coxeter polynomial divided by $p$ and $\tilde p$;
- the family's reduced characteristic polynomial for $t$ from 7 to 40. Its coefficients, less those of $g\cdot(y-t+1)$, are polynomials in $t$ of degree at most four, so this proves the identity for every $t$.

The search is left out of the default run: `cargo test --release --locked --offline --features experimental --test cubic_stretches seven_hubs -- --ignored`. The same command runs the searches for the [nonreciprocal quartics](#which-nonreciprocal-quartic-units-are-stretches) and sextics. The default replay divides the squared-variable adjacency law $Q$ by $g$ on **all 83 cubic level trees through trace 20**. Here $\det(zI-A)=z^{n\bmod 2}Q(z^2)$; [`Cartan::squared_law`](../../../src/experimental/cartan.rs) counts matchings in `i128` without expanding the Coxeter polynomial. Divisibility certifies a mode; the [branch certificate](certificate.md) certifies that it is the top mode.

If the **whole Coxeter law** is wanted instead, [`Cartan::coxeter_law`](../../../src/experimental/cartan.rs) multiplies the matching polynomials in the Coxeter variable for the components of a simply laced forest. Its test `tree_coxeter_laws_match_the_ordered_matrix_product` checks the coefficients against the characteristic polynomial of the ordered product of reflections. This saves work, not coefficient range: the expanded answer must still fit `i64`.

**What the published tree results decide.** [Salez's Theorem 1](https://arxiv.org/abs/1302.4423) realizes every totally real algebraic integer as a tree **adjacency eigenvalue**, not necessarily the largest. [Schaeffer's Theorem 10](https://arxiv.org/abs/2111.14256) decides whether such an eigenvalue $\mu$ occurs on a rooted tree of height two when $\mu^2$ has degree three: the conjugates of $\mu^2$ must admit an interlacing set of integers and its minimal polynomial must have a root modulo two. This too is an eigenvalue test, not a spectral-radius test. [Dong and Zhang's Theorems 2–4](https://arxiv.org/abs/2504.06617) do characterize the adjacency **spectral radius** by a positive branch recursion; they solve the maximum-degree question explicitly for $\mu=\sqrt{k}$ with integral $k\ge2$. None of these three results states the cubic Coxeter coefficient test. The construction above supplies the positive eigenvector for each admissible pair $(t,s)$.

## Which reciprocal quartics are tree stretches?

**Every Salem number of degree four is a finite tree stretch. So is the largest root of every irreducible reciprocal quartic with four positive real roots.** These are the only two cases. For a monic irreducible $p=x^4-ax^3+bx^2-ax+1$ over the integers, put
$$T=a+4,\quad D=2a+b+2,\quad \Delta=a^2-4b+8,\qquad g(y)=y^2-Ty+D.$$
The coefficient test is $\Delta>0,\ T>0,\ D>0,\ T+\sqrt{\Delta}>8$. Indeed $p=x^2g(x+2+1/x)$, so for a tree both roots $y_-<y_+$ of $g$ must be squared adjacency eigenvalues. Neither can be zero (that would give $x=-1$), and a stretch above one requires $y_+>4$. These are precisely the stated inequalities. If $0<y_-<4$, the smaller pair lies on the unit circle; if $y_->4$, it is a second positive reciprocal pair. Equality at 4 would give $x=1$.

**One level suffices.** Choose an integer $\ell$ strictly between the roots: take 4 in the Salem case and $\lfloor T/2\rfloor$ otherwise. The discriminant is nonsquare by irreducibility and is 0 or 1 modulo 4, so the gap is at least $\sqrt5$. Give the center degree $c=T-\ell$ and attach $m=-g(\ell)=c\ell-D$ outer hubs. Since $0<m<c\ell$, the center has room: pack up to $\ell$ hubs per connector and fill unused places among its $c$ neighbors with leaves. At a connector carrying $k$ hubs, give each hub $\ell-k$ leaves.

On the center's color class consider $A^2$, where $A$ is the adjacency matrix. With weights constant on the outer hubs its action is $\left(\begin{smallmatrix}c&m\\1&\ell\end{smallmatrix}\right)$: each outer hub sees the center once, itself $\ell-k+1$ times and its $k-1$ siblings once. This matrix has characteristic polynomial $g$. The weights $(y_+-\ell,1)$ are positive, so $y_+$ is the squared spectral radius of the tree, not just an eigenvalue. The larger solution of $x+2+1/x=y_+$ is therefore its Coxeter stretch.

This answers a different question from [Salez's tree eigenvalue theorem](https://arxiv.org/abs/1302.4423). It also fits [McKee and Smyth's structural classification of Salem trees, Theorem 16(a)](https://arxiv.org/html/math/0503480v1#Thmtheorem16): with $\ell=4$, deleting the center leaves isolated vertices and branches of spectral radius 2 (their squared adjacency matrices on the outer hubs have constant row sum 4). Interlacing then permits only one adjacency eigenvalue above 2. Their theorem describes the tree shapes; the coefficient construction here starts from the given quartic. Neither the degree-four result nor that structural theorem says that every Salem number of arbitrary degree is a tree stretch.

Replay `cargo test --locked --offline --features experimental --test cubic_stretches reciprocal_quartic`. It builds each tree with `StretchTree::from_levels` on $g$ and the level $\ell$, then checks the coefficient substitution and the two-step walk counts on the constructed trees for both kinds of quartic, including the smallest Salem quartic $x^4-x^3-x^2-x+1$.

## How many nodes does a higher degree need?

**Six for each pair of Coxeter roots off the unit circle. A nonreciprocal quartic stretch needs 24 nodes, and two 24-node trees have one. A quintic stretch needs 30, but no 30-node tree has one, and a 31-node tree does.**

The bound counts pairs, not degree. Let the stretch have minimal polynomial $p$ of degree $d$, and let $\tilde p$ be its monic reversal, whose roots are the inverses of $p$'s. Suppose $p\ne\tilde p$. Then no conjugate lies on the unit circle: its inverse would be its complex conjugate, a common root of two irreducible polynomials, making them equal. Every Coxeter root of a tree is positive or on the circle, since $\lambda+1/\lambda+2=\mu^2$. So all $d$ conjugates are positive, and the Coxeter polynomial, being reciprocal, carries $\tilde p$ as well: $d$ pairs off the circle, $d$ adjacency eigenvalues above 2, at least $6d$ nodes. Every odd degree is of this kind, since an odd set of roots closed under $x\mapsto1/x$ contains $\pm1$. A stretch with $p=\tilde p$ needs only one pair for each conjugate above 1. For $\phi^2$ that is one pair, and the six-node star carries it. For a Salem number of any degree it is also one pair, so this bound asks only six nodes.

**Where the bound is attained.** Let a tree on $6k$ nodes have $k$ eigenvalues above 2. As at 18 nodes, it is a tree on $6k-6$ nodes with $k-1$, and a six-node tree hung from it by one edge. The hung tree has such an eigenvalue itself: removing the node it hangs from leaves it and $6k-7$ other nodes, which hold at most $k-2$. Only two six-node trees have one: the star, and the five-node star with one edge subdivided. So hanging those two again and again reaches every tree that attains the bound: 2 on 6 nodes, 11 on 12, 131 on 18, 2050 on 24 and 38193 on 30.

**Degree four at 24 nodes.** Join hubs through shared neighbors and fill each hub to its degree with leaves, as in the cubic witness. Two trees:

- hubs of degrees 5, 6, 7 and 5 in a row, each sharing one neighbor with the next;
- hubs of degrees 5, 6 and 6 around one shared neighbor, one of those 6-hubs sharing a second neighbor with a fourth hub of degree 6.

Both have the Coxeter polynomial $(x+1)^{16}\,p\,\tilde p$, with $p=x^4-8x^3+14x^2-7x+1$ and $\tilde p=x^4-7x^3+14x^2-8x+1$. A factor of $p$ would have positive roots with product 1, so it would be $x-1$ or some $x^2-tx+1$. But $p(1)=1$, and two factors of the second kind would make $p$ its own reversal. So $p$ is irreducible. The stretch is its largest root, near 5.7834: $p(4)=-59$, while $\tilde p(x+4)=x^4+9x^3+26x^2+24x+1$ has no positive root.

No other 24-node tree has a nonreciprocal quartic stretch. Such a stretch puts all eight roots off the circle into $p\,\tilde p$, and a factor with no root off the circle is cyclotomic. So the Coxeter polynomial with its cyclotomic factors divided out is $p\,\tilde p$ exactly. The replay builds the 2050 trees, divides out every cyclotomic polynomial of degree up to 24, and looks for the split: the $x^7$ and $x^6$ coefficients leave one integer to try. Only these two trees pass.

**Degree five at 31 nodes.** A 30-node tree with a quintic stretch would have five eigenvalues above 2 and leave $p\,\tilde p$ with $p$ an irreducible quintic. Of the 38193 trees, only two leave a residual that splits into quintic halves. In both trees one half is $(x^2-3x+1)(x^3-7x^2+6x-1)$ and the other is its monic reversal. Their stretch is cubic, the root of $x^3-7x^2+6x-1$ near 6.0329, with $\phi^2$ beside it:

- three hubs of degree 6 around one shared neighbor, one of them sharing a second neighbor with a fourth hub of degree 6, which shares a neighbor with a hub of degree 5;
- a hub of degree 7 sharing one neighbor each with two hubs of degree 5 and a hub of degree 6, which shares a neighbor with another hub of degree 6.

So no 30-node tree has a quintic stretch. One more node is enough. Hubs of degrees 5, 7, 5, 7 and 6 in a row have 31 nodes and the Coxeter polynomial $(x+1)^{21}\,p\,\tilde p$, with $p=x^5-10x^4+29x^3-30x^2+10x-1$ and $\tilde p=x^5-10x^4+30x^3-29x^2+10x-1$. Here $p(1)=-1$ and no $x^2-tx+1$ divides $p$, so $p$ is irreducible. The stretch is its largest root, near 5.8970: $p(11/2)<0$, while $\tilde p(x+11/2)$ has only positive coefficients. Whether another 31-node tree has a quintic stretch, and what degree six and beyond need, is not searched here.

Replay `cargo test --locked --offline --features experimental --lib a_quartic_stretch`. It checks in exact integer arithmetic:

- the node counts, eigenvalue counts and Coxeter polynomials of the three witnesses;
- that $p$ is irreducible and carries the largest root, for the quartic and the quintic;
- the 2050 trees on 24 nodes, and the two that split.

The 30-node search is `cargo test --release --locked --offline --features experimental --lib no_thirty_node -- --ignored`. It is left out of the default run for its cost. It also hangs all six six-node trees, and reaches the same 2050.

## Which nonreciprocal quartic units are stretches?

A candidate is $p=x^4-ax^3+bx^2-cx+1$ with four positive roots, $a>c$ and $p(1)\ne0$. The family below supplies a tree at every trace from eight onward, but whether every candidate is a stretch is open.

**The candidates.** The reciprocal quartics are settled [above](#which-reciprocal-quartics-are-tree-stretches). By the last section, a nonreciprocal quartic stretch is the top root of an irreducible $p=x^4-ax^3+bx^2-cx+1$ with four positive roots, so $a,b,c>0$. The Coxeter polynomial is reciprocal, so the stretch also exceeds the inverse of each conjugate. Three conditions on the integers say all of this.

*Four real roots.* With $a,b,c>0$ the signs alternate, so real roots are positive. Let $s_k$ be the sum of the $k$-th powers of the roots, an integer by Newton's identities. The matrix $(s_{i+j})_{0\le i,j\le3}$ is $V^{\mathsf T}V$ for the Vandermonde matrix $V$ of the roots. It is positive definite exactly when the roots are real and distinct: a complex pair contributes twice the real part of a square, which takes negative values. So the condition is that its four leading minors are positive.

*$p(1)\ne0$ and $a\ne c$.* A factor of $p$ has positive roots with product 1. So it is $x-1$, the cubic beside $x-1$, or some $x^2-tx+1$, and two factors of the last kind make $p$ its own reversal. With $p(1)\ne0$ and $a\ne c$ there is no factor.

*$a>c$.* Let the roots be $\lambda_1\le\lambda_2\le\lambda_3\le\lambda_4$ and $\pi=\lambda_1\lambda_4=1/(\lambda_2\lambda_3)$. The top root exceeds every inverse exactly when $\lambda_4>1/\lambda_1$, that is $\pi>1$. And

$$a-c=\sum\lambda_k-\sum1/\lambda_k=(\pi-1)\,\bigl[(1/\lambda_1+1/\lambda_4)-(\lambda_2+\lambda_3)\bigr].$$

If $\pi>1$, the two pairs in the bracket have the same product $1/\pi$, and $1/\lambda_1\ge1/\lambda_2=\pi\lambda_3>\lambda_3$. Of two pairs with one product, the pair with the larger top has the larger sum, so $a>c$. If $\pi<1$ the same holds for the reversal and $c>a$. If $\pi=1$ the roots pair into inverses and $a=c$.

The first candidate is (8,14,7), the quartic of the two 24-node trees. The table below counts candidates by trace.

**The law.** Write $d=a-c$ and $i=p(1)=b-a-c+2$. The stretch is the top root of $p$ exactly when the squared spectral radius is the top root of

$$h(y)=X\,Y-d^2\,(y-4),\qquad X=(y-4)(y-a)+i,\quad Y=(y-4)(y-c)+i.$$

Its roots are $\lambda+1/\lambda+2$ over the roots of $p$, because $x^4\,h(x+1/x+2)=p\,\tilde p$. Like the cubic's $g$ it is a product less a square, here times $y-4$, and $h(4)=p(1)^2$. It is irreducible: a proper factor of $h$ would give $p\,\tilde p$ a proper reciprocal factor, and neither $p$ nor $\tilde p$ is reciprocal.

**A family at every trace.** Let $1\le i\le c-6-\max(0,\,d^2-d-1)$. Then $j=c-6-i$ and $k=j+1+d-d^2$ are not negative. Build the tree from

- a center hub of degree 6;
- on one connector with it, $i$ hubs of degree 5 and $j$ hubs of degree 6;
- $d^2$ hubs of level $a-1$ around the center;
- below each of those, $k$ hubs of level 5.

As in the cubic tree, a hub of level $\ell$ shares one connector with the hub above it and $n-1$ hubs of its own kind, and has degree $\ell-n+1$. Write $U=X+d^2$ and $V=Y+y-4$. Since $c=i+j+6$ and $a=i+d^2+k+5$,

$$V=(y-4)(y-5)-i(y-5)-j(y-4),\qquad U=(y-a+1)(y-5)-k.$$

Weigh the center by $UV$, the hubs of degree 5 by $(y-5)U$, those of degree 6 by $(y-4)U$, the hubs of level $a-1$ by $(y-5)V$ and the hubs of level 5 by $V$. The weights on the first connector sum to $U\,[V+i(y-5)+j(y-4)]=(y-4)(y-5)\,U$. So $M$ returns $4(y-5)U+(y-4)(y-5)U$ at a hub of degree 5 and $5(y-4)U+(y-4)(y-5)U$ at a hub of degree 6, each $y$ times the weight. A hub of level 5 gets $5V+(y-5)V$. A hub of level $a-1$ gets $(a-1)(y-5)V+UV+kV$, which is $y\,(y-5)V$ by the form of $U$. At the center, $M$ returns $y\,UV$ less

$$(y-5)\,\bigl[U\,(V-y+4)-d^2\,V\bigr]=(y-5)\,\bigl[(X+d^2)\,Y-d^2\,(Y+y-4)\bigr]=(y-5)\,h.$$

So at each root of $h$ the weights are an eigenvector of $M$.

The roots are real and above 4. $U(a-1)=-k\le0$, so $U$ has real roots, and at a nonreal $y$ the weight $(y-5)U$ is not zero. $M$ is symmetric and has no eigenvector there, so no root of $h$ is nonreal. For $y\le4$ both $X$ and $Y$ are at least $i$ and $-d^2(y-4)\ge0$, so $h>0$ there. Each root of $h$ then gives two positive roots of $p\,\tilde p$, and $(a,b,c)$ is a candidate.

The weights are positive at the top root. Let $\rho\ge a-1$ be the top root of $U$. There $X=-d^2$, so $h(\rho)=-d^2\,V(\rho)$. From $c$ on, $Y\ge i$ and $V>0$, and $\rho\ge a-1\ge c\ge7$. So $h(\rho)<0$ and $h$'s top root lies above $\rho$, where $U$, $V$, $y-4$ and $y-5$ are all positive. A positive eigenvector belongs to the top eigenvalue, as for the cubic, so $h$'s top root is the squared spectral radius and the top root of $p$ is the stretch.

There is room. Spread the $d^2$ hubs $\lceil d^2/5\rceil$ to a connector: the center then meets at most six connectors. Put the hubs of level 5 up to five to a connector. A hub of level $a-1$ keeps degree at least $a-\lceil d^2/5\rceil$, more than the $1+\lceil k/5\rceil$ connectors it meets, because $a=i+d^2+k+5$.

In the tree's own numbers the family is every $i\ge1$, $d\ge1$ and $j\ge\max(0,\,d^2-d-1)$, with $c=i+j+6$, $a=c+d$ and $b=a+c-2+i$: three free integers, as many as a candidate has. At $d=1$ it is every $b$ from $2a-2$ to $3a-10$ with $c=a-1$. At $(i,j,d)=(1,0,1)$ it is the row of hubs 5, 6, 7 and 5 on 24 nodes. It holds 13 of the 24 candidates through trace 11 and 76 of the 298 through trace 16.

**What happens as the trace rises on one ray?** Fix $d=a-c$ and $i=p(1)$. Raising the trace by one sends $(a,b,c)$ to $(a+1,b+2,c+1)$, so the next polynomial is $p_+(x)=p(x)-x(x-1)^2$.

If $i>0$, every successor of a candidate is a candidate, with a strictly larger top root. Indeed, the four positive roots have product one and none is one. The positive sign of $p(1)$ puts an even number above one, hence two on each side. At the old smallest and largest roots $p_+$ is strictly negative; at zero, one and sufficiently large $x$ it is positive. These five signs give four distinct positive roots, the last beyond the old largest root. Since $d>0$ and $p_+(1)=i\ne0$, the irreducibility and top-root criteria above still hold. Once $c\ge i+6+\max(0,d^2-d-1)$, the family just proved supplies a tree at every step. For instance, the ray from $(12,20,9)$ reaches that family at $(15,26,12)$. The ray argument alone gives no tree before the threshold.

If $i<0$, the ray has only finitely many candidates. All four roots of $h$ exceed four, since $\lambda+1/\lambda+2>4$ for positive $\lambda\ne1$. Thus the linear coefficient of $h(4+t)$ is negative: it is minus the sum of the triple products of the four positive shifted roots. From $X\,Y-d^2(y-4)$ that coefficient is $i(8-a-c)-d^2$, so $|i|(a+c-8)<d^2$. For fixed $d,i$ this bounds $a$ since $c=a-d$; it is necessary, not sufficient.

**Which traces on the ray are candidates?** Set $u=1/(1-x)$. Positive roots $x<1$ correspond to $u>1$, and roots $x>1$ to $u<0$. Dividing $p(x)=0$ by $x(x-1)^2$ gives a horizontal-line test for the trace:

$$a=F(u)=4+\frac1{u(u-1)}+(d-i)u+i u^2.$$

For $i>0$, $F$ is strictly convex on each branch and tends to $+\infty$ at both ends of each. Indeed, the reciprocal term is $1/(u-1)-1/u$, whose second derivative is positive on both branches. For $u>1$, $F(1-u)=F(u)-d(2u-1)<F(u)$. Thus there are four distinct positive roots exactly when $a>\min_{u>1}F(u)$: crossing that higher minimum gives two intersections on each branch.

For $i<0$, $F$ increases from $-\infty$ to $+\infty$ on $u<0$, so there is always one root above one. On $u>1$ its second derivative is $2/(u-1)^3-2/u^3+2i$, strictly decreasing from $+\infty$ to $2i$. Its first derivative therefore rises then falls, tending to $-\infty$ at both ends. If it never becomes positive there are no candidates. Otherwise $F$ has one local minimum followed by one local maximum. The candidate traces are **exactly the integers strictly between those two heights**: there and only there are three further distinct roots, all below one. Neither endpoint counts, since a tangent gives a repeated root.

For example, the entire $d=5$, $i=-1$ ray contains just $(13,18,8)$. Here $F'(2)=5/4>0$, placing the minimum in $(1,2)$ and the maximum above 2. In $(1,2)$, $F>12$ because $u(4-u)(u-1)(2-u)<4\cdot(1/4)=1$. Above 2, $F<4+9+1/2$ because $6u-u^2\le9$. Yet $F(3/2)=145/12<13<F(3)=79/6$. Only trace 13 lies between the extrema. This decides candidacy without enumerating trees; the witness is a separate result of the branch census below.

At the top root $x$ the squared radius differs from the trace by an exact correction:

$$x+2+1/x-a=\frac{(d-i)x-d}{(x-1)^2}.$$

Indeed, multiplying the difference of the two sides by $x(x-1)^2$ gives $p(x)$. On an infinite candidate ray $x\ge a/4$ since the roots sum to $a$, so the correction tends to zero and $x-(a-2)$ tends to zero as well.

**No single center at the first candidate.** The cubic construction does not carry over. Take a tree whose hubs, apart from one center of degree $a_0$, all have levels around that center, $m_\ell$ of them at level $\ell$. Let $y$ be an eigenvalue of $M$ that is not an integer. Summing its rows over one connector of $n$ hubs of level $\ell$ gives $y-\ell$ times their total weight equal to $n$ times the center's. The center's weight is not zero, or every weight would be. So the center's row reads

$$f(y)=y-a_0-\sum_\ell\frac{m_\ell}{y-\ell}=0.$$

If $h$'s top root is such an eigenvalue, then $h$ divides the numerator of $f$, and all four roots of $h$ are zeros of $f$. But $f$ increases between consecutive levels, so it has at most one zero there. **An integer must lie strictly between any two roots of $h$.** At (8,14,7), $h=y^4-23y^3+194y^2-712y+961$ is $1$ at 4, $-5/16$ at $9/2$ and $1$ at 5. Two roots lie between 4 and 5, so no such tree has this stretch, whatever the number of levels. Through trace 16 the same test fails for 145 of the 298 candidates.

**Fewest nodes under a seven-hub bound.** These are minima only among trees with a color class of at most seven nodes. Each entry gives $(b,c)$ and the minimum at the indicated trace $a$; a dash means the search proved there is no such tree. A larger color class can still carry the same stretch.

| Trace | $(b,c)$: fewest nodes |
|---:|---|
| 8 | (14,7): 24 |
| 9 | (16,8): 34; (17,8): 30; (18,8): 26 |
| 10 | (17,8): 30; (18,8): 35; (18,9): —; (19,9): 38; (20,9): 36; (21,9): 32; (22,9): 36 |
| 11 | (18,8): —; (19,9): —; (20,9): 46; (21,9): 43; (22,9): 29; (20,10): —; (21,10): —; (22,10): —; (23,10): 42; (24,10): —; (25,10): 40; (26,10): 42; (27,10): 30 |
| 12 | (20,9): — |
| 13 | (18,8): —; (21,9): —; (23,9): —; (26,10): 44; (29,11): 45; (32,11): 49; (30,12): —; (34,12): —; (36,12): 51; (37,12): 44; (38,12): 44 |
| 14 | (30,11): 59; (37,12): 44; (38,12): 47; (43,13): 48; (44,13): 52 |
| 15 | (44,13): 45; (49,14): 44; (50,14): 44; (51,14): 46 |
| 16 | (49,14): 62; (51,14): 60; (55,15): 46; (56,15): 58; (57,15): 55; (58,15): 61 |

**Splitting the square.** Replace the one mixed connector by $r$ copies, with $rs=d^2$, and replace the child level 5 by an integer $q>4$. Put

$$m=i/(q-4),\quad n=c-q-r-m,\quad e=a+4-q,\quad k=(q-4)(a-q)-i-s.$$

Use positive integers $m,r,s$ and nonnegative integers $n,k$. The center has degree $q+r$. Each mixed connector carries $m$ hubs of degree 5 and $n$ of degree $q+1$. The other $s$ hubs have level $e$, with $k$ hubs of level $q$ below each. Pack the high hubs $\lceil s/q\rceil$ to a connector and the lower hubs up to $q$ to a connector. The center has room, and $e\ge\lceil s/q\rceil+\lceil k/q\rceil$ leaves room at every high hub. Complete the prescribed degrees with leaves. Taking $(q,r)=(5,1)$ recovers the first family.

The two branch denominators are
$$U=(y-e)(y-q)-k=X+s,\qquad V=(y-4)(y-q)-m(y-q)-n(y-4)=Y+r(y-4).$$
With center weight $UV$, the two mixed hub weights are $(y-q)U,(y-4)U$ and the high and lower weights are $(y-q)V,V$. The mixed weights plus the center sum to $(y-4)(y-q)U$ on each mixed connector, so $M$ returns $y$ times the weight at each mixed hub. The two remaining hub rows hold because $(y-e)(y-q)=U+k$ and the lower level is $q$. At the center the deficit is $(y-q)[U(V-r(y-4))-sV]=(y-q)h$, since $rs=d^2$. For a candidate, the larger of the two largest roots of $U,V$ is at least $q$ (both quadratics are nonpositive there). They cannot share that root: it would also solve the irreducible quartic $h$. At the larger root $h=-sV<0$ if $U=0$, or $h=-r(y-4)U<0$ if $V=0$. Thus the top root of $h$ lies farther right, where all the weights are positive. This certifies the **spectral radius** on the constructed tree, not just an eigenvalue.

For $(12,20,9)$ take $(q,r)=(5,3)$: each of three mixed connectors carries one degree-5 hub, and each of three level-11 hubs carries three level-5 hubs. This gives 84 vertices despite the seven-hub exclusion. Through trace 16 the split carries 203 of the 298 candidates. It needs $p(1)\ge1$; six candidates have $p(1)<0$, the first being (13,18,8).

**One branch search for the whole census.** Give the [branch search](certificate.md) the same $h$ for every candidate. At the center it allows leaves and at most two types of branch. A simple type joins hubs carrying only leaves; a deeper type joins equal hubs, each carrying leaves and copies of one simple type. The center equation selects counts; the certificate tests the resulting tree at the **largest** root of $h$. Neither the family, the split, nor a list of exceptional trees is input to this search.

| Trace | Candidates | Of these, in the split | Found by the branch search |
|---:|---:|---:|---:|
| 8 | 1 | 1 | 1 |
| 9 | 3 | 2 | 3 |
| 10 | 7 | 6 | 7 |
| 11 | 13 | 9 | 13 |
| 12 | 22 | 16 | 22 |
| 13 | 35 | 24 | 35 |
| 14 | 50 | 35 | 49 |
| 15 | 71 | 46 | 71 |
| 16 | 96 | 64 | 96 |

For example, (16,51,15) needs only 40 nodes in a tree with simple branches. The census stops at its first certified witness; it does not minimize over larger menus or over all trees. It certifies two witnesses directly from their pinned branches: (16,40,15) on 256 nodes and (16,46,15) on 144. Both have two deeper types at a center of degree fourteen. This avoids rebuilding the large child menus that found them.

(14,36,13) takes three branch types at its center. It has no tree with a color class of at most seven nodes, and no level tree on $h$ at three levels or on $h\cdot(y-r)$ at four for an integer $r$. Nor does it have a tree whose center carries leaves and one or two [branch types](certificate.md), a type being a simple connector of any size or a connector to equal hubs that each carry copies of one simple type of any size, and none whose center carries three simple types. The search sieves all 1,022,422 such types, none escapes, and $h$ is irreducible modulo a small prime. With three types of which exactly one is deeper it finds seven trees, on 106, 114, 114, 120, 208, 216 and 248 nodes. The smallest has a center with three leaves and one branch of each type: a connector to eight hubs with 0, 0, 0, 0, 0, 5, 6 and 6 leaves, a connector to four hubs with 2, 2, 9 and 9 leaves, and a connector to one hub of degree six, which carries three leaves and two connectors to seven hubs with two leaves each. Wider menus remain untried, so a smaller tree is not excluded: three types with two or three of them deeper, four types, hubs that carry two child types, connectors that mix hub kinds, and deeper recursion.

Replay `cargo test --locked --offline --features experimental --test cubic_stretches quartic`. It checks in exact integer arithmetic:

- the 298 triples through trace 16 by the leading minors, their counts by trace, four sign changes above 0, the top root of $p\,\tilde p$ as $p$'s and not $\tilde p$'s, and $h(4)=p(1)^2$;
- the quartic rays through trace 18: strict top-root growth at each positive-$i$ step, the negative-$i$ bound, the exact radius correction, and the family tree certificate wherever its threshold is met;
- $x^4h(x+1/x+2)=p\,\tilde p$ at three values of each of $a$, $b$ and $c$, which is the identity, since both sides have degree at most two in each;
- each of the family's 76 trees through trace 16 by the branch certificate. The squared law divides by $h$ on all 76; the expanded 64-bit Coxeter polynomial also divides by $p$ and $\tilde p$ on the 48 where it fits;
- the roots of $h$ above each integer for the 298 triples: two between 4 and 5 at the first, and 145 triples with no integer between some two adjacent roots;
- the split at trace 12, including the 84-node tree and Coxeter division on the ten whose law fits;
- the split's tree for each of the 203 candidates it carries through trace 16 by the branch certificate, with their counts by trace. The squared law divides by $h$ on the 192 where it fits 128-bit coefficients; the expanded 64-bit Coxeter polynomial also divides by $p$ and $\tilde p$ on the 83 where it fits;
- the 40-node tree for (16,51,15) from simple branches, by the branch certificate and Coxeter division;
- the 106-node tree for (14,36,13), by the branch certificate and by the squared law divided by $h$.

To print the two-type witnesses (center leaves and branches with parent labels and copy counts), run `cargo test --release --locked --offline --features experimental --test cubic_stretches quartic_branch_census -- --ignored --nocapture --test-threads=1`. The replay checks all nine counts. Only (14,36,13) is missing after the bounded menus and pinned witnesses. For that law it searches up to three types with **no size cap** on the simple child types, requiring the search to be exhaustive and allowing at most one deeper type in a triple. The seven results all use three types, one deeper, and the 106-node tree comes first. This last check, not a miss in a bounded menu, excludes a one- or two-type tree.

The independent minimum-size and level exclusions have their own replay: `cargo test --release --locked --offline --features experimental --test cubic_stretches seven_hubs_find_the_smallest_quartic_witnesses -- --ignored`.

**Four hub classes decide a whole family with no search.** Split a tree's hubs into four classes so that squared adjacency sends class-constant weights to class-constant weights. Call two classes linked when hubs of each share a connector, and suppose no three classes are pairwise linked: the class graph is then a path or a star. It cannot be a four-cycle: a hub farthest from a fixed one lies on a single connector, which holds at most two classes, so its class has only one link. Let $u,v,w,z$ be the diagonal of the $4\times4$ class matrix and give each link the product of its two entries, a positive integer since squared adjacency is symmetric. With no cycle among the classes, the characteristic polynomial depends on these alone. On a path with products $P,R,Q$ in order it is

$$\big[(Y-u)(Y-v)-P\big]\big[(Y-w)(Y-z)-Q\big]-R(Y-u)(Y-z),$$

and on a star around the class of $v$ it is

$$(Y-v)(Y-u)(Y-w)(Y-z)-P(Y-w)(Y-z)-R(Y-u)(Y-z)-Q(Y-u)(Y-w).$$

The class matrix has a positive eigenvector, which lifts to the tree, so its top eigenvalue is that of the tree's squared adjacency. **If the tree has the stretch of an irreducible $h$, this polynomial is $h$**, and finitely many matrices can qualify. All four roots of $h$ exceed 4, so the symmetric form of the matrix minus $4I$ is positive definite: $u,v,w,z\ge5$, with sum fixed by the trace, and on a path $0<P<(u-4)(v-4)$. On a path, $Y=u$ shows that $P$ divides $h(u)$ and gives $Q=(u-w)(u-z)+h(u)/P$; the quadratic coefficient then gives $R$, and the values at 0 and 1 settle the rest. On a star, $u,w,z$ are distinct, $P=-h(u)/((u-w)(u-z))$ and likewise $R$ and $Q$, the trace gives $v$, and nothing is left to check.

To turn a class matrix into a tree, root it at a hub that is alone in its class. Every other class then sits at one depth, and every connector joins its parent to hubs of one class. A hub's diagonal entry counts its leaves, its connectors below and the hubs on its own connector. A link of product $\pi$ puts $\pi$ child hubs under each parent. If a child has $f$ of its diagonal left after its connectors below, one connector holds at most $f$ of them, so the parent needs $\lceil\pi/f\rceil$ connectors and no fewer. The groups may be uneven: a hub in a group of $g$ takes $f-g$ leaves. Working inward from the outermost class, the tree exists exactly when every $f$ is positive and the root has room for its connectors. The branch certificate checks each tree on its own edges. A star rooted in its middle class is a [level tree](#which-cubic-units-are-stretches) on three levels.

| Trace | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Class trees (distinct laws) | 1 | 1 | 4 | 8 | 14 | 20 | 33 | 39 | 57 | 69 | 96 |
| Of these, no split from either anchor | 0 | 0 | 0 | 3 | 4 | 6 | 10 | 10 | 15 | 23 | 30 |

On this range **every class matrix builds**: each path or star of four classes with the law's polynomial gives a tree when rooted at one of its classes, so the first row also counts the laws that have such a matrix, and the matrix's arithmetic alone decides. Replay `cargo test --locked --offline --features experimental --test cubic_stretches class_trees`. Together the two direct constructions carry **106 of 124** at trace 17 and **135 of 162** at trace 18.

**What division recovers.** At the end of a class path the law and its end-deleted minor obey $P=(y-a)D-bE$. Monic division gives the diagonal $a$, then the positive link product $b$ and next monic minor $E$. A fork is not a path: the minor at its branching class factors into the laws of its arms, and the residues give separate link products. Do not require strict interlacing at every deletion. In the five-class fork of $(18,44,15)$ below, deleting the center leaves both a leaf of diagonal 13 and an arm with law $(y-12)(y-6)-7=(y-13)(y-5)$. The full law and this minor share 13.

There is a bounded way to obtain the minors without assuming a witness. Except for a pure star, each four- or five-class shape ends in an arm $u,v,w$ where the first two classes have degrees one and two in the class graph. If their link products are $b,c$ in order, write $H=[(y-u)(y-v)-b]E-c(y-u)F$. Deleting $u,v$ leaves $E$, and deleting $w$ as well leaves $F$. The spectral interval bounds $u,v$; the trace of the square bounds the sum of all link products. Evaluate at $u$ to get $E(u)=-H(u)/b$. The trace fixes its next-to-leading coefficient; if $E$ is cubic, comparing the coefficient of $y^3$ fixes the remaining coefficient from $c$. Now divide for $F$. Recover a path tail by monic division, or a fork by splitting its quadratic $F$ into leaf factors. For a star use the border residues directly; two equal leaves contribute their sum after canceling one common factor. This recovers the four-class path and star lists through trace 18 and the five-class lists for the ten rows below, including the seven paths for $(18,50,17)$. Replay `cargo test --release --locked --offline --features experimental --test cubic_stretches division_recovers -- --test-threads=1`.

**The ordinary ideal class group does not separate the two outcomes.** $(9,17,8)$ has a four-class path; $(18,46,17)$ has no four-class path or star. Both orders $\mathbb Z[y]/(h)$ have class number one. Their discriminants are respectively $7537$ and $881\cdot20533$, both squarefree, so these are the maximal orders. In a totally real quartic every ideal class has an integral representative of norm at most $3\sqrt{\mathrm{disc}}/32$ (Minkowski), here 8 and 398 after rounding down. The [certificate](../../../tests/stretches/orders.rs) enumerates every monic irreducible factor $f$ of $h\bmod p$ with $p^{\deg f}$ in that range. For each it verifies a generator $g(y)$: $f\mid g\bmod p$ puts it inside the prime ideal, and $|N(g)|=p^{\deg f}$ proves equality. Thus all the primes needed to generate the class group are principal on both sides. Replay `cargo test --locked --offline --features experimental --test cubic_stretches ordinary_ideal_class -- --test-threads=1`. The obstruction is not a missing ideal class; the shape, entries and connector room still matter. This does not rule out other arithmetic tests or larger tree shapes.

**At traces 17 and 18, direct constructions certify 281 of the 286 candidates. Branch menus supply two more, $(17,62,16)$ and $(17,49,15)$.** Each row counts a law once, under the first construction that builds a tree whose squared spectral radius the branch certificate confirms.

| Trace | Candidates | Split | Four classes after split | Five classes after four | Direct total | Menu only | Open |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 17 | 124 | 83 | 23 | 15 | 121 | 2 | 1 |
| 18 | 162 | 105 | 30 | 25 | 160 | 0 | 2 |

The [obstructions below](#quartic-obstructions-for-the-three-open-laws) specify what is ruled out. Replay the direct constructions with `cargo test --release --locked --offline --features experimental --test cubic_stretches direct_quartic_census -- --ignored --test-threads=1`. Only the 45 laws left after the split and four-class construction enter the five-class enumeration.

The 638-node tree of $(17,49,15)$ has ten leaves and three connectors at the center. One connector leads to a hub with seven leaves and four more connectors, each joining two hubs with six and seven leaves. Each of the other two center connectors joins six hubs; each hub has one leaf and a connector joining five hubs, one with six leaves and four with eight. The default test `pinned_638_node_quartic_tree` checks the top squared root on those edges and independently divides the squared law on seven equitable hub classes by the quartic. It needs no menu. To repeat the discovery, run `cargo test --release --locked --offline --features experimental --test cubic_stretches search_for_the_638_node_quartic_tree -- --ignored --test-threads=1`.

For comparison, the split carries one trace-17 law and four trace-18 laws only from the reversed anchor, since $(a,b,c)$ and $(c,b,a)$ share a law. Of the 41 and 57 left by the split, small branch menus certify 35 and 51, respectively: a connector at the center joins at most four to six hubs and a child type has at most three. Twelve are reached by neither the split nor those menus: (17,24,10), (17,49,15), (17,42,16), (17,48,16), (17,53,16), (17,54,16), (18,44,15), (18,46,17), (18,50,17), (18,52,17), (18,62,17) and (18,66,17). Nine of the twelve have $a-c=1$, the least a candidate allows.

**A wider search was run once and is not replayed here.** [`BranchTree::search`](../../../src/experimental/star/sieve.rs) keeps simple types of any size and one or two types at the center. Over all 286 laws it was raised through child types of at most 0, 1, 2, 4 and 7 hubs, stopping at the first that gave a tree. It returned a tree for 281: 144 with no deeper type, 120 at one hub, 7 at two, 8 at four and 2 at seven. The two at seven are (17,49,15), on 638 nodes from a menu of 10,252,044 types, and (18,50,17), on 514 nodes. The five it missed are (17,24,10), (17,42,16), (17,54,16), (18,46,17) and (18,52,17). On those it was then run further. It was exhaustive with no tree for (17,24,10) and (18,46,17) with child types of at most seven hubs, 42,093,837 types each and about seven minutes a law; for (18,52,17) at nine, 48,168,516 types; and for (17,54,16) at eleven, 8,519,065 types. For (17,42,16) at nine it returned trees on 334 and 340 nodes. Its memory was not measured, and the run was stopped for the load it put on the machine; the replay above therefore keeps to small menus.

**Class trees settle two of the twelve and bound the other ten.** (17,42,16) has one class path, with diagonal 5, 15, 8, 13 and products 1, 1, 23. Its tree has 82 nodes: a hub with 4 leaves, a connector to a hub with 13 leaves, a connector to a hub with 5 leaves, and under that hub two connectors, one holding 13 bare hubs and one holding 10 hubs with 3 leaves each. (17,54,16) has two class paths. The smaller tree, on 70 nodes, comes from diagonal 7, 14, 9, 11 with products 5, 1, 13; the other path has diagonal 7, 13, 10, 11 and products 5, 1, 17. These trees put 23, 13 or 17 hubs under one parent in uneven groups of up to 13 or 11, which the menus above do not hold. The other ten laws are irreducible and admit no class matrix, path or star. So **no tree of any size whose hubs fall into four classes linked without a cycle has their stretch.** A tree with more classes, or with three classes pairwise linked as on a mixed connector, is not ruled out by this list; both cases are taken up below. Seven of the ten have $a-c=1$. Replay `cargo test --locked --offline --features experimental --test cubic_stretches four_classes`.

**Five classes settle six of the ten and bound the last four.** A fifth class adds one eigenvalue. With $h$ irreducible, the $5\times5$ class matrix has polynomial $h(Y)(Y-r)$ for an integer $r$ from 0 up to the top root, since squared adjacency has no negative eigenvalue. Five classes linked without a cycle form a path, a fork or a star. In each case the polynomial is a sum over matchings of the class graph: a matching contributes the product of minus its link products and of $Y$ minus the diagonal entry over the classes it leaves. So the diagonal sums to the trace of $h$ plus $r$; at a leaf class of diagonal $d$ the link product divides $h(d)(d-r)$; and once two leaf links are chosen, the other two products solve a linear equation. Diagonal entries lie between the least and the greatest eigenvalue, so the list is finite. Six laws have a matrix, and each matrix below builds a certified tree:

| law | class graph | diagonal | link products | $r$ | nodes |
|---|---|---|---|---:|---:|
| (17,48,16) | fork | 5, 11, 6, 10, 10 | 29, 13, 1, 21 | 1 | 103 |
| (17,53,16) | path | 6, 10, 5, 11, 10 | 1, 33, 2, 18 | 1 | 376 |
| (18,44,15) | fork | 13, 9, 14, 12, 6 | 9, 19, 1, 7 | 13 | 143 |
| (18,50,17) | path | 11, 8, 15, 9, 13 | 13, 3, 1, 26 | 13 | 162 |
| (18,62,17) | path | 9, 13, 14, 9, 11 | 12, 1, 1, 11 | 13 | 78 |
| (18,66,17) | fork | 4, 5, 13, 14, 8 | 11, 3, 1, 7 | 1 | 81 |

A path lists its classes and its links in order. A fork lists a leaf class, the center, the other leaf class, the arm and the arm's leaf class; its products are those of the two leaf links at the center, the link to the arm and the arm's leaf link. (18,50,17) has seven class paths and the other five laws one matrix each; no law of the ten has a class star. Each size is the smallest the constructor builds over the law's matrices and the five roots, not a minimum over all trees. The four remaining laws, (17,24,10), (17,49,15), (18,46,17) and (18,52,17), have no five-class matrix of any shape. So **no tree of any size whose hubs fall into four or five classes linked without a cycle has their stretch.** Six or more classes, or five classes linked in a cycle, are not ruled out; four classes linked in a cycle are, next. Replay the six trees with `cargo test --locked --offline --features experimental --test cubic_stretches five_class`, and the full list of matrices, about two seconds on one thread, with `cargo test --release --locked --offline --features experimental --test cubic_stretches five_classes_settle -- --ignored`.

#### Quartic obstructions for the three open laws

For $(17,24,10)$, $(18,46,17)$ and $(18,52,17)$, the [quartic obstruction proofs](quartic-obstructions.md) rule out four hub classes, five hub classes linked without a cycle, and nine or fewer equitable classes for ordinary adjacency. They also rule out [every level tree](quartic-obstructions.md#level-trees), whatever the cofactor, and [one simple connector per law](quartic-obstructions.md#branch-denominators) when all center branches are simple. None is an exclusion of arbitrary trees.

## Which sextic Salem numbers are tree stretches?

The bounded level and connector searches below certify 5886 laws through trace 12; the branch search certifies the remaining 210. These are counts by search, not lower bounds on the depth a tree needs. A sextic Salem number $\lambda$ has the reciprocal minimal polynomial $p=x^6+ax^5+bx^4+cx^3+bx^2+ax+1$, and its trace is $-a$. Since $p$ is reciprocal, $p=x^3g(x+2+1/x)$ for the cubic hub law
$$g(y)=T(y-2),\qquad T(z)=z^3+az^2+(b-3)z+c-2a.$$
Its roots satisfy $0<y_1<y_2<4<y_3$, with $y_3=\lambda+1/\lambda+2$. Each root below 4 is a pair of conjugates on the unit circle. A tree has stretch $\lambda$ exactly when $y_3$ is the top eigenvalue of $A^2$. For a reciprocal stretch the Coxeter polynomial then carries $p$ itself, not $p$ times its reversal. The trace exceeds $-2$, and $T$'s top root lies below $4-a$. That root bounds $|b-3|$ by $4+4(4-a)$ and $|c-2a|$ by $4(4-a)$, so every trace bound leaves a finite list. The replay enumerates it exactly: three distinct real roots of $g$, all positive, one above 4, and none an integer. For a monic cubic, no integer root means irreducible.

**Levels.** `StretchTree::from_levels` builds [the level tree](#which-cubic-units-are-stretches) on $g$ at any levels where the counts are whole and positive and the center has room. Its center row increases between consecutive levels. So the roots of a level tree's hub law interlace its levels, [for any number of levels](#which-nonreciprocal-quartic-units-are-stretches). A level tree on $g$, or on any multiple $g\cdot q$, therefore needs an integer strictly between $y_1$ and $y_2$. Two levels on $g$ reach 5712 laws through trace 12. Three levels on $g\cdot(y-6)$ at $(2,3,8)$ reach two more, $(a,b,c)=(-9,-17,-15)$ and $(-12,-20,-15)$, on 48 and 63 nodes.

**Connectors that mix levels.** Let the center, of degree $a$, share a connector $K$ with hubs carrying $e_v$ leaves each. On the center's color class the positive eigenvector of $A^2$ at $y$ has $w_v=s_K/(y-e_v)$ on each hub, where $s_K=w_c+\sum_{v\in K}w_v$. Hence $s_K=w_c/(1-\varphi_K)$ with $\varphi_K=\sum_{v\in K}1/(y-e_v)$, and the center row reads
$$y-a=\sum_K\frac{\varphi_K}{1-\varphi_K}.$$
A connector of $k$ hubs with $\ell-k$ leaves each contributes $k/(y-\ell)$: that is a level. Mixing leaf counts on one connector moves its pole off the integers, to a root of $1-\varphi_K$. Write $D_K=\prod_{v\in K}(y-e_v)$ and $E_K=D_K-D'_K$. Clearing the center equation modulo $g$ gives three integer linear equations in the center degree and the two copy counts, without requiring $E_K$ to be invertible. [`ConnectorTree::from_cubic`](../../../src/experimental/star/connector.rs) tries single types and pairs with at most three hubs per type. It uses determinants for independent columns; otherwise it checks the remaining integer counts, bounded by the center degree $a<y_3$. It keeps a tree only if the top root belongs to $g$, not its cofactor. That root lies above all connector poles, making the weights positive. This gives 172 more trees.

The smallest-trace case where no level tree exists is $x^6-4x^4-7x^3-4x^2+1$, with stretch near 2.6751. Its hub law $g=y^3-6y^2+5y-1$ has roots near 0.3080, 0.6431 and 5.0489. A center of degree 3 carries:

- one leaf;
- a connector to one leaf;
- a connector to two leaves and a hub with one leaf.

That makes 9 nodes, and
$$y-3=\frac1{y-1}+\frac{3y-2}{y^2-4y+2},$$
which clears to $(y-2)\,g(y)$. The pole $2-\sqrt2\approx0.5858$ separates 0.3080 from 0.6431. Read from the other color class, the same tree has a center of degree 4 with connectors of leaf counts $\{0\}$ and $\{0,1\}$. That reading's pole $(3-\sqrt5)/2\approx0.3820$ does the same.

**A wider connector.** For $(a,b,c)=(-3,-15,-23)$ the center has degree 6: give it two leaves, three connectors of type $\{0\}$ and one of type $\{0,0,1,1,1\}$. These are 18 vertices, nine on each side. The last connector has $\varphi=2/y+3/(y-1)$, so the center equation is
$$y-6=\frac{3}{y-1}+\frac{5y-2}{y^2-6y+2}.$$
Clearing denominators gives $(y-4)(y^3-9y^2+6y-1)=(y-4)g(y)$. Since $g(8)<0<g(9)$, its top root is above every connector pole and leaf count. The positive weights therefore certify the **top** eigenvalue, not merely a factor. This tree lies outside both the three-hub-per-connector census and the seven-hub color-class search.

**Deeper branches.** Connectors may hang from hubs as well as from the center, to any depth, and [the branch recursion](certificate.md) covers them all. In terms of $b_v=1/h_v$ and $\varphi_K=\sum_{v\in K}b_v$, a hub $v$ of degree $d_v$ has
$$h_v=y-(d_v-1)-\sum_{K'}\frac{\varphi_{K'}}{1-\varphi_{K'}}$$
over its child connectors $K'$, and the center, of degree $a$, obeys
$$f(y)=y-a-\sum_K\frac{\varphi_K}{1-\varphi_K}=0.$$
Depth two, where every $b_v=1/(y-e_v)$, is the connector identity above.

**The secular function increases between consecutive poles.** By induction from the leaves, $h_v'>0$ wherever $h_v$ is finite. A leaf hub has $h_v=y$. In general $h_v'=1-\sum_{K'}\varphi_{K'}'/(1-\varphi_{K'})^2$ with $\varphi_{K'}'=\sum_{u\in K'}b_u'$, and each $b_u'=-h_u'/h_u^2$ is negative, so every term of the sum only adds. The same computation gives $f'>0$. At a pole of $\varphi_K$ the term $\varphi_K/(1-\varphi_K)$ tends to $-1$, so $f$'s poles are the roots of the $1-\varphi_K$ for the center's connectors. Since $\varphi_K$ decreases through 1 there, $f$ runs from $-\infty$ to $+\infty$ between consecutive poles and has exactly one zero in each gap. When $f$ vanishes modulo $g$, its denominators are units of $\mathbb Q[y]/(g)$, so every root of $g$ is a zero of $f$. Two roots of $g$ in one gap are therefore impossible: some center connector has $1-\varphi_K=0$ strictly between $y_1$ and $y_2$. A level puts that root at an integer; a mixed or deeper branch need not.

Take $x^6-x^5-x^4+x^3-x^2-x+1$, with stretch near 1.5560 and $g=y^3-7y^2+12y-1$, whose roots are near 0.0878, 2.7135 and 4.1987. A separating pair of levels has whole counts but lacks room, and the bounded connector search finds no tree. A hub of degree 3 shares one neighbor each with hubs of degrees 2, 1 and 1. The hub of degree 2 shares a second neighbor with another hub of degree 2. On 10 nodes,
$$y-3=\frac2{y-1}+\frac{y-2}{(y-1)(y-3)}$$
clears to $g$.

The bounded level and connector searches, the seven-hub search and the wider connector above all miss one case of trace 3: $x^6-3x^5-2x^4+3x^3-2x^2-3x+1$, with $(a,b,c)=(-3,-2,3)$ and stretch near 3.3999. Its hub law $g=y^3-9y^2+19y-1$ has roots near 0.0540, 3.2520 and 5.6940. The integer 1 separates the small roots, but a separating pair of levels lacks room at the center. A center of degree 4 carries three paths of two edges and a connector to two hubs. One of those hubs has a leaf and a path of two edges; the other starts a path of three edges. On 16 nodes, eight in each color class,
$$y-4=\frac3{y-1}+\frac{2y-3}{(y-1)(y-4)}$$
clears to $g$. The poles 1 and 4 interlace $y_1<1<y_2<4<y_3$. Every denominator is positive at $y_3$, so this is the top eigenvalue. Neither color class has at most seven nodes, so the seven-hub search cannot see this tree.

**Sixteen nodes are necessary.** Any smaller tree has a color class of at most seven nodes. On that class the squared adjacency matrix would have to carry the top root of $g$. One or two nodes cannot do so: the cubic has no rational root. The [exact search on three to seven hubs](#which-cubic-units-are-stretches) finds no such tree, even with the other class unrestricted. Here $5<y_3<6$, so each hub degree, a diagonal entry, is at most five. This excludes every smaller tree, regardless of its branch types. The witness escapes the search by one node on each side.

Replay `cargo test --locked --offline --features experimental --test cubic_stretches a_deeper_branch_carries_the_smallest_open_sextic`. It also checks the boundary in the other direction: at the same trace, $(-3,-5,-3)$ has a 16-node tree split seven and nine, which the search finds.

**A branch menu closes the census.** A branch is a connector with everything below it. [`BranchTree::from_cubic(law, branch_nodes)`](../../../src/experimental/star/branch.rs) proposes trees with one or two branch types at the center plus leaves. The replay allows up to 12 vertices per branch. The center equation holds at all three roots of $g$, and a leaf adds 1 at each. Subtracting the equation at $y_3$ therefore leaves two linear equations in the copy counts, and the leaves are what remains at $y_3$. Indexing types by the angle of their two differences avoids trying every pair. Floating point proposes; it cannot certify nonexistence. The constructor returns the fewest vertices among its certified proposals, with `node_count()` and `edges()` for drawing:

- it certifies each proposal with [`BranchTree::carries`](certificate.md);
- independently, the census checks that the crate's Coxeter polynomial of the returned tree is divisible by $p$.

All 210 open cases are reached; the largest tree has 116 nodes, for $(-12,-41,-57)$. Five numbers of the seven-hub table get smaller trees, each with both color classes above seven nodes: $(-8,-23,-34)$, $(-8,10,-17)$, $(-6,-6,-15)$, $(-6,-4,-13)$ and $(-5,-17,-25)$.

**What stays open.** Through trace 12, no sextic Salem number is left. The two- and three-level constructions and the bounded connector search leave 210 cases to the branches. For 130 of them, the small roots share a unit interval, so by interlacing no level tree exists on any multiple of $g$. For each of the other 80, a separating pair of levels has whole positive counts but too few places at the center. The replay tries every pair on $g$ and every triple on $g(y)(y-r)$ with integer $0\le r<y_3$; failure there does not exclude higher-degree multiples. The [cubic section's search](#which-cubic-units-are-stretches) tests all color classes of at most seven hubs for the 79 of these cases through trace 8 and finds 22 trees, on 10 to 27 nodes. Past trace 12, whether every sextic Salem number is a tree stretch stays open here.

| trace | numbers | two levels | three levels | connectors | branches |
|---|---|---|---|---|---|
| 0 | 4 | 3 | 0 | 1 | 0 |
| 1 | 15 | 13 | 0 | 1 | 1 |
| 2 | 39 | 31 | 0 | 3 | 5 |
| 3 | 79 | 69 | 0 | 5 | 5 |
| 4 | 139 | 125 | 0 | 5 | 9 |
| 5 | 221 | 204 | 0 | 5 | 12 |
| 6 | 324 | 302 | 0 | 13 | 9 |
| 7 | 445 | 417 | 0 | 12 | 16 |
| 8 | 592 | 554 | 0 | 16 | 22 |
| 9 | 758 | 713 | 1 | 21 | 23 |
| 10 | 943 | 888 | 0 | 24 | 31 |
| 11 | 1153 | 1088 | 0 | 30 | 35 |
| 12 | 1384 | 1305 | 1 | 36 | 42 |

No sextic Salem number has trace $-1$. The table gives minima among trees with a color class of at most seven nodes. Every entry of at most 16 nodes is therefore a global minimum: a smaller tree would still be in the search. For larger entries that argument stops at 16.

| $(a,b,c)$ | trace | nodes | hub degrees | connectors |
|---|---|---|---|---|
| (-1, -1, 1) | 1 | 10 | 3, 2, 1, 1, 2 | {1,2} {1,3} {1,4} {2,5} |
| (-2, -10, -15) | 2 | 17 | 3, 1, 1, 6, 1, 4 | {1,2} {1,3} {4,5} {1,4,6} |
| (-2, -4, -3) | 2 | 14 | 2, 2, 1, 2, 2, 4 | {1,2} {1,3} {2,4,5,6} |
| (-2, -2, 1) | 2 | 12 | 4, 2, 1, 1, 1, 2 | {1,2} {1,3} {1,4} {1,5} {2,6} |
| (-2, -1, 3) | 2 | 12 | 3, 2, 1, 1, 2, 2 | {1,2} {1,3} {1,4} {2,5,6} |
| (-2, 0, 1) | 2 | 11 | 3, 2, 1, 2, 2 | {1,2} {1,3} {2,4,5} |
| (-3, -13, -19) | 3 | 21 | 4, 1, 1, 1, 7, 1, 5 | {1,2} {1,3} {1,4} {5,6} {1,5,7} |
| (-3, -5, -3) | 3 | 16 | 2, 2, 1, 2, 2, 2, 4 | {1,2} {1,3} {2,4,5,6,7} |
| (-3, -1, 5) | 3 | 14 | 4, 2, 1, 1, 1, 2, 2 | {1,2} {1,3} {1,4} {1,5} {2,6,7} |
| (-4, -15, -22) | 4 | 21 | 8, 1, 1, 2, 1, 6, 1 | {1,2} {1,3} {4,5} {1,4,6} {6,7} |
| (-4, -3, 2) | 4 | 20 | 2, 2, 3, 2, 1, 6, 3 | {1,2} {1,3} {4,5} {2,4,6} {6,7} |
| (-4, -1, 6) | 4 | 15 | 2, 1, 3, 2, 2, 2, 2 | {1,2,3} {1,4,5,6,7} |
| (-5, -17, -25) | 5 | 25 | 7, 1, 8, 1, 1, 3, 3 | {1,2} {3,4} {1,3,5,6,7} |
| (-5, -3, -11) | 5 | 21 | 7, 2, 4, 5, 1, 1 | {1,2} {1,3,4} {3,5,6} |
| (-5, -3, 1) | 5 | 19 | 3, 7, 1, 1, 2, 1, 3 | {1,2} {1,3} {1,4} {5,6} {2,5,7} |
| (-5, -3, 4) | 5 | 21 | 3, 1, 1, 2, 2, 5, 6 | {1,2} {1,3} {4,5} {1,4,6,7} |
| (-6, -6, -15) | 6 | 25 | 9, 2, 2, 3, 2, 3, 3 | {1,2} {1,3} {2,4} {3,5,6,7} |
| (-6, -4, -13) | 6 | 26 | 5, 2, 8, 2, 6, 1, 1 | {1,2} {3,4} {1,3,5} {1,6,7} |
| (-7, -21, -31) | 7 | 27 | 11, 1, 1, 3, 1, 8, 1 | {1,2} {1,3} {4,5} {1,4,6} {6,7} |
| (-7, -4, -15) | 7 | 26 | 3, 2, 7, 2, 9, 1, 1 | {1,2} {3,4} {1,3,5} {5,6,7} |
| (-8, -23, -34) | 8 | 26 | 12, 1, 1, 1, 8, 1, 1 | {1,2} {1,3} {1,4} {5,6} {1,5,7} |
| (-8, 10, -17) | 8 | 27 | 8, 3, 5, 6, 2, 2 | {1,2} {1,3,4} {3,5,6} |

The 210 numbers the branches reach are listed in the test file, in census order, as `SHARED` (130, small roots in one unit interval) and `ROOM` (80, a separating pair without room), and the tree the branch menu returns for each is pinned in `BRANCH_TREES` by its leaves and its branch types' copies and parents.

Replay `cargo test --locked --offline --features experimental --test cubic_stretches sextic`. In exact integer arithmetic it checks:

- the census through trace 4, route by route, and its 20 open cases by condition;
- the 9-node tree, the smallest sextic Salem number's 8-node star, and the 18-node wider-connector witness on their own adjacency;
- the 22 trees of the search's table, each for a number open in the census: the branch certificate and the crate's Coxeter polynomial divided by $p$;
- the 16-node tree for $(-3,-2,3)$ and the pinned trees of all 210 open cases, each by the branch certificate and by the crate's Coxeter polynomial, about a tenth of a second.

Every tree from levels or connectors is certified the same way, by the [branch certificate](certificate.md) on its own edges; a three-level tree's law $g\cdot(y-r)$ has $r$ below $y_3$, so $g$'s top root is still its squared spectral radius. Two replays are left out of the default run: `cargo test --release --locked --offline --features experimental --test cubic_stretches sextic -- --ignored`. One certifies the census through trace 12 with its two three-level trees, and checks its 210 open cases by condition, about a second in release. The other runs the seven-hub search through trace 8 and matches the table of its trees. The default run also runs the branch menu over all 210 open cases, which finds a certified tree for each with no more nodes than the pinned one.

## Which odd polygons give a tree stretch?

**Yes for 5, 7, 9 and 15 sides. For 11 and 13 sides any witness must have radius at least four.** Here radius means the fewest edges from a best-placed center to its farthest vertex. The 15-gon attains radius three, and so do the heptagon and nonagon trees below; for all three, three is the least radius possible. These results do not give a tree for every odd polygon.

Let $n=2m+1$. The longest diagonal divided by the side is $s=\sin(m\pi/n)/\sin(\pi/n)=1/(2\sin(\pi/(2n)))$. Put $x=s^2$ and $y=x+2+1/x$. We need a tree with **adjacency spectral radius** $\sqrt y$, not merely one with this eigenvalue. The conjugates of $x=1/(2-2\cos(\pi/n))$ are obtained by replacing $\pi/n$ by $k\pi/n$ for odd $1\le k<n$ coprime to $n$: these are the embeddings of the real cyclotomic field of conductor $2n$. Thus $x$ is the largest conjugate, and every conjugate is greater than $1/4$. For $n\ge7$, $s>2$, so $x$ also exceeds every **inverse** conjugate. Consequently $y$ is the largest conjugate of the required squared radius.

The polynomials can be read without rounding a chord. The smallest positive eigenvalue of the path on $n-1$ vertices is $1/s$. Reverse its even characteristic polynomial in the squared variable and make it monic. The path determinant recurrence gives $Q_0=1,\ Q_1=x-1,\ Q_m=(2x-1)Q_{m-1}-x^2Q_{m-2}$. Its roots are the inverse squared positive path eigenvalues. Removing the factors for proper divisors of $n$ leaves the minimal polynomial $p_n$ of $s^2$. If $h_n$ is the minimal polynomial of $y$ of degree $d$, substituting back gives $x^d h_n((x+1)^2/x)=p_n(x)\tilde p_n(x)$ for the nonreciprocal cases below: two conjugates could give the same $y$ only if they were reciprocals. For the pentagon the two factors coincide and the substitution gives just $p_5$.

| Sides | $p_n(x)$ | Tree |
|---:|---|---|
| 5 | $x^2-3x+1$ | Five leaves on one hub; stretch $\phi^2$. |
| 7 | $x^3-6x^2+5x-1$ | Hub degrees $(5,6,6)$ in a row, 18 vertices. |
| 9 | $x^3-9x^2+6x-1$ | Hub degrees $(5,10,6)$ in a row, 22 vertices. |
| 15 | $x^4-24x^3+26x^2-9x+1$ | The depth-three tree below, 678 vertices; no claim of least order. |

For the first three rows the hub-class determinant is $h_n$: the matrix has the listed degrees on the diagonal and ones between consecutive hubs. All remaining zero adjacency modes contribute $x+1$ to the Coxeter polynomial with multiplicity $4,12,16$, respectively. This identifies the actual stretch, not just a factor of the law.

**A tree for the 15-gon.** At one central vertex attach the following branches. Each starts with one neighbor of the center; “$u$ stars of $a$ leaves” means join that neighbor to each of the $u$ star centers by an edge.

| Copies | First group | Second group |
|---:|---|---|
| 6 | 3 stars of 5 leaves | 3 stars of 7 leaves |
| 6 | 6 stars of 5 leaves | 1 star of 6 leaves |
| 3 | 1 star of 5 leaves | 2 stars of 8 leaves |
| 1 | 5 stars of 4 leaves | 9 stars of 5 leaves |

At squared adjacency value $y$, eliminate the leaves first. A branch with groups $(u,a),(v,b)$ contributes $P/D$ to the center equation $y=\sum cP/D$, with $c$ its copy count, $P=(y-a)(y-b)$ and $D=P-u(y-b)-v(y-a)$. Clearing one denominator per row gives exactly

$$h_{15}(y)(y^2-18y+71)(y^3-32y^2+293y-700),\qquad
h_{15}(y)=y^4-41y^3+486y^2-2276y+3721.$$

The first two rows share a denominator; the repeated factor from clearing it is not evidence of a new mode. Since $h_{15}(24)<0<h_{15}(25)$, its largest root is above 24. There $a,b<y$ and $u/(y-a)+v/(y-b)<1$ in every row (already strict at 24). Starting with weight one at the center, the neighboring weight is $P/(\sqrt y D)>0$; the star centers and leaves then also have positive weights. Perron's theorem gives the spectral radius. Thus the reciprocal Coxeter polynomial contains both $p_{15}$ and its monic reversal, and the polygon square is its largest root.

**What the shallow trees rule out.** Root any tree of radius at most three at its center. A branch may now have *any* counts $u_a$ of stars with $a$ leaves, including $a=0$. Its contribution is $1/(1-\sum_a u_a/(y-a))$. Reduce modulo two. Only the parities of the star counts at even and odd $a$ remain. In order (neither, even only, odd only, both), the four possible branch readings are

$$1,\qquad y/(y+1),\qquad (y+1)/y,\qquad y(y+1)/(y^2+y+1).$$

At the center only the parity of the number of copies of each reading matters. The common denominator is $L=y^4+y$. The reductions of $h_{11},h_{13},h_{15}$ are respectively $y^5+y^3+1,\ y^6+y^3+1,\ y^4+y^3+1$, all coprime to $L$. Thus canceling branch denominators loses none of these factors: if the tree works, its reduced $h_n$ must divide $L$ times the center equation's difference. None of the 16 sums passes for 11 or 13 sides. For 15 sides exactly one passes: the last two readings occur oddly, the first two evenly. Radius two permits only the first two readings, so cannot work. Passing this parity test alone does **not** prove existence; that takes the positive tree above.

**Any fixed radius.** The four readings are the second step of one recursion. A leaf reads $1$. A vertex whose children's readings sum to $s$ reads $y/(y-s)$, and its **pivot** is $y-s$. The tree's law in $y$, namely $\mu^N\varphi(\mu)$ for $N$ vertices, is the product of all pivots. Modulo two only the parity of each reading among the children counts. So the readings of branches of height at most $h$ form a finite set $G_h$, and the sums available below one vertex form its $\mathbb F_2$-span $V_h$. The sets $G_0,\dots,G_3$ have $1,2,4,16$ elements.

The factor $\pi=y$ needs no pole test: every nonempty tree's scaled law $\mu^N\varphi(\mu)$ vanishes at $y=0$, even when $0$ is not an adjacency eigenvalue (a single edge). A leaf's pivot is $y$, but its reading is $y/y=1$.

For any other irreducible $\pi$, let $\eta$ be its nonzero root in $\mathbb F_2[y]/(\pi)$. Carry the pair $(\varphi(T_v),\varphi(T_v-v))$ evaluated at $\sqrt\eta$. When the first entry is nonzero, the reading is $\sqrt\eta$ times the second entry divided by the first. A child with pair $(0,b)$, $b\ne0$, is a pole. With all other children finite, one pole gives the parent a nonzero first entry and reading $0$; two poles give $(0,0)$. A zero pair propagates to every ancestor, preserving the eigenvalue $\sqrt\eta$ without dividing by zero.

Take the lowest vertex whose first entry vanishes. Every reading below it is finite, so its pivot $y-s$ vanishes there. Conversely each generic sum $s$ comes from a multiset of branches: if a denominator already vanished lower down, that subtree is itself a witness; otherwise a vanishing pivot supplies one at this vertex. Hence **some tree of radius at most $R$ has a reduced law divisible by $\pi$ exactly when $\pi$ divides the numerator of $y-s$ for some $s\in V_{h-1}$ with $1\le h\le R$.** To test a nonzero $\eta$ in the residue field, stop at the first radius $h$ for which $\eta$ belongs to the evaluated span $V_{h-1}$; until then all denominators are invertible.

Each reading has numerator and denominator of equal degree. So a pivot's numerator has degree one more than its sum's denominator, and that denominator divides the least common multiple $\Lambda_{R-1}$ of the denominators in $G_{R-1}$. **At radius $R$ a passing irreducible factor has degree at most $\delta_R\le\deg\Lambda_{R-1}+1$.** Here $\delta_R\le|G_{R-1}|\,\delta_{R-1}+1$ and $|G_h|\le2^{|G_{h-1}|}$, so the bound is finite at every radius. Computed exactly: $\delta_1,\delta_2,\delta_3=1,2,5$, and $\deg\Lambda_3=31$ gives $\delta_4\le32$. Exactly nine irreducible factors pass by radius three:

$$y,\ y+1,\ y^2+y+1,\ y^3+y+1,\ y^3+y^2+1,\ y^4+y^3+1,\ y^4+y^3+y^2+y+1,\ y^5+y^2+1,\ y^5+y^4+y^2+y+1.$$

The 13-gon's sextic fails by degree alone, and the 11-gon's quintic is not on the list. The heptagon and nonagon share the reduction $y^3+y^2+1$, which first passes at radius three.

**The parity test stops at radius four for 11 and 13.** Both reduced laws pass at radius four. The spider with legs $1,2,3,4$ (11 vertices) has law $y^6(y^5-10y^4+33y^3-44y^2+22y-3)$, which reduces to $y^6$ times the 11-gon's quintic. Over the integers it is a different monic quintic, so $h_{11}$ does not divide it. Shifted by $6$ all its coefficients are positive, so all its roots lie below $6$; the polygon's $y$ exceeds $6$ because $s>2$. Similarly, take a center with three branches: a path of two; a vertex carrying a leaf and a path of two; a vertex carrying a path of two and a path of three. This 13-vertex tree has law $y^7(y^6-12y^5+52y^4-103y^3+96y^2-38y+5)$, again with all roots below $6$. It passes for 13 sides by parity only. So reduction modulo two cannot decide whether 11 or 13 sides have a witness of radius four.

**Radius four with two nonleaf branch shapes.** Neither polygon has a witness with a radius-four center carrying leaves and copies of at most two distinct nonleaf rooted shapes of at most 16 vertices each. There is no separate cap on the number of copies or leaves: at the Perron root $y_+$ every branch reading is at least one, so the center equation bounds its degree by $\lfloor y_+\rfloor$. For 11 and 13 sides the bounds 14 and 19 suffice: $h_{11}(y+15)$ and $h_{13}(y+20)$ have positive coefficients.

Here the modular test proves an **exclusion**, not existence. Start with a leaf and take multisets of children three times, retaining all branches of at most 16 vertices: there are 12,333 rooted shapes of height at most three, including the leaf. If the center equation holds at $y_+$, clearing denominators gives an integer polynomial divisible by $h_n$. It must then hold at each of three roots $r_1,r_2,r_3$ of $h_n$ modulo $1\,000\,003\,577$, provided the branch denominators are invertible there. The replay verifies the roots and every inverse. Replace each reading $f$ by $(f(r_1)-f(r_3),f(r_2)-f(r_3))$: leaves now contribute zero. Tabulate this pair times every permitted copy count for every shape, including zero. For neither polygon can two entries sum to the pair for $y$. This checks the whole stated class without enumerating trees separately for each center multiplicity. It does not exclude larger branches or three distinct nonleaf shapes; existence at radius four remains open. Replay `cargo test --locked --offline --features experimental --lib polygon_radius_four_two_branch_shapes_and_leaves`.

**Polygons with $3^k$ sides need growing radius.** Reduce modulo a prime above $2$. With $\zeta=e^{i\pi/n}$, $1/x=2-\zeta-\zeta^{-1}$ becomes $t=\omega+\omega^{-1}$, where $\omega$ is a primitive $n$-th root of unity, and $y$ becomes $t+1/t$. Since $2$ is a primitive root modulo $3^k$, $\omega$ has degree $2\cdot3^{k-1}$. Since $-1$ is a power of $2$, $t$ has degree $3^{k-1}$. The map $t\mapsto t+1/t$ loses at most a factor two, and $3^{k-1}$ is odd. So the reduced $h_{3^k}$ is irreducible of degree $3^{k-1}$, the degree of $h_{3^k}$ itself. A tree of radius $R$ with $\sqrt y$ among its eigenvalues therefore needs $3^{k-1}\le\delta_R$: radius at least $3$ for 9 sides, $4$ for 27 and 81, and $5$ for 243. Since every $\delta_R$ is finite, the required radius grows without bound in $k$. The residue-field recursion sharpens this: the least radius passing modulo two is $3$ for 9 sides, $4$ for 27 and exactly $5$ for 81. The 81-gon fails through radius four. It passes at radius five on a 95-vertex tree built from 19 branch types, and that tree's law is checked to vanish at the residue of $y$ by expanding at each root, independently of the span search. For the nonagon the hub tree attains radius three. For 27 and 81 sides these are only lower bounds for a real witness; the 95-vertex tree passes by parity only, and no tree is claimed. A construction for every odd $n$ remains undecided here.

Replay `cargo test --locked --offline --features experimental --lib odd_polygon`. It factors the path and hub laws over the integers, clears the four branch denominators and checks positivity, then tries every branch parity without a vertex-count cutoff. It also builds the readings through height three as reduced fractions over $\mathbb F_2$. It factors every pivot, runs the residue-field recursion for $7$ to $15$ sides and for $9$, $27$ and $81$ sides from the cyclotomic residue, and checks the integer laws of the two radius-four trees. Last, it checks the 81-gon's radius-five tree.
