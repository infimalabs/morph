# Trees and lattices

## [Find where a star first stretches, and what the stretch cannot name](../ladder/star.md#other-stars-other-laws-goldens-ladder-holds-plastics)

$$\begin{aligned}
\det A_{a,b,r}&=qs+ps+pq-pqs=pqs\Big(\frac1p+\frac1q+\frac1s-1\Big), &(p,q,s)&=(a+1,b+1,r+1),\\
C_{1,3,4}&=(x+1)H,\quad C_{1,2,9}=(x+1)(x^4+1)H, &H&=x^8-x^5-x^4-x^3+1,\\
\mu&=\sqrt\lambda+1/\sqrt\lambda<3/\sqrt2\ \Rightarrow\ \lambda<2, &\lvert\det A_{1,3,4}\rvert&=2,\quad\lvert\det A_{1,2,9}\rvert=4.
\end{aligned}$$

For the star with Coxeter law $C_{a,b,r}$, the hub's Schur complement in the Cartan matrix $A_{a,b,r}$ is $\det A/(pqs)$ (static condensation). Its sign gives the [signature and three affine cases](../ladder/star.md#other-stars-other-laws-goldens-ladder-holds-plastics). The root $\lambda\approx1.280638$ of $H$ is the stretch of $Y_{2,4,5}$ in [McMullen, Theorem 7.6](https://people.math.harvard.edu/~ctm/papers/home/text/papers/cox/cox.pdf). The same factor at rank 13 shows that a growth rate does not name the star; $\lvert\det A\rvert$ separates the two lattices. For the ceiling, adjacency maps the radial weight $2^{-d/2}$ to at most $3/\sqrt2$ times itself, strictly less at the tips ([Collatz](https://eudml.org/doc/168987)–[Wielandt](https://doi.org/10.1007/bf02230720)). Supersilver, the root of $x^2(x-2)=1$ at $2.2056$, is out of reach.

The two laws on the middle line are the $k=3$ case of $C_{1,k-1,2k+3}=(x^{k+1}+1)C_{1,k,k+1}$ for every $k\ge2$. Changing the arms this way adds roots of unity but leaves every root off the unit circle unchanged. See the [shared-star factorizations](../ladder/trees.md) for the derivation and the other arm families.

GA reading: each root reflection sends $v$ to $-\alpha v\alpha^{-1}$. For the ordered product $V$ of $n=1+a+b+r$ roots, the lap is $v\mapsto(-1)^nVvV^{-1}$; dropping the sign at odd rank reverses the output vector. The lap has finite order below the floor, a shear along the null root at the floor, and a reciprocal pair of null stretch directions above it; see [HARM.REFLECT](../../atlas/harm.md#harmreflect--reflections-among-neighbors).

Status: proved for every star; the test checks the three floor families through rank 18 or 21 and the $k=3$ laws.

```sh
cargo test --locked --offline --features experimental --lib three_affine_floors_and_one_shared_stretch
```

## [Tune a weighted star to its parabolic threshold](../../atlas/harm.md#tune-the-transition-at-fixed-rank)

$$\begin{aligned}
S&=\textstyle\sum_i a_i/(a_i+1), &s(g)&=2-g^2S,\qquad g_*=\sqrt{2/S},\\
h_0&=1,\quad h_{i,j}=g_*(1-j/(a_i+1)), &(2I-B(g_*))h&=0,\\
(C-I)(x,y)&=2(y-x)(1,1), &C^k&=I+k(C-I)\quad\text{on the critical color plane}.
\end{aligned}$$

The hub Schur complement locates the signature change. At the threshold the adjacency eigenvalue is $2$, and the two-color reflection lap has a nonzero square-zero part, not a second fixed line. The rotation angle below and log stretch above both turn on with a square root. GA reading: the roots still have square $2$ and give defined [twisted sandwiches](../../atlas/harm.md#harmreflect--reflections-among-neighbors) even though the full form is singular.

Independent hub weights give the ellipsoid $\sum_i r_i g_i^2=2$, $r_i=a_i/(a_i+1)$. A tangent direction satisfies $\sum_i r_i g_i d_i=0$; its straight line drops the Schur pivot by $Dt^2$, $D=\sum_i r_i d_i^2$. The normalized curve preserves the pivot and moves the radical; the straight line instead gives $\log\lambda\sim 2\sqrt D\,|t|/\|h\|$ for the hub-one null profile $h$. [Proof and two-sided replay](../../atlas/harm.md#tune-the-transition-at-fixed-rank).

Status: proved for every star. On arms $(1,1,1)$, $(1,2,5)$ and $(2,3,5)$ the test checks the fixed profile and four-lap shear to $10^{-12}$. At $g_* \pm 10^{-5}$ the squared onset ratios differ from one by less than $2\times10^{-4}$.

```sh
cargo test --locked --offline --features experimental --example pump_entry common_hub_weight_tunes_a_parabolic_star
```

## [Read a star's determinant as the signed area of its triangle](../ladder/star.md#other-stars-other-laws-goldens-ladder-holds-plastics)

$$\begin{aligned}
\prod_{k=1}^{m}\frac{k+1}{k}&=m+1, &\det A_{a,b,r}&=pqs\Big(\frac1p+\frac1q+\frac1s-1\Big)=\frac{pqs\,\varepsilon}{\pi},\quad \varepsilon=\frac\pi p+\frac\pi q+\frac\pi s-\pi,\\
\det A_{E_n}&=\prod_{k=1}^{n-1}\frac{k+1}{k}\cdot\frac{9-n}{n}=9-n, &D_r&=[r]\,(1-z^2-z^3)+z^r[2][3]=E_{r+3}.
\end{aligned}$$

For arms $a,b,r$, the corner orders are $(p,q,s)=(a+1,b+1,r+1)$. Eliminating each arm from the tip gives the pivots $(k+1)/k$, leaving $\varepsilon/\pi$ at the hub. Ordering the chain first on $E_n$ leaves the last pivot $(9-n)/n$. These shears preserve the determinant: the multiplier on the top blade under the Cartan matrix $A$, not under the lap.

The [signed angle excess](../ladder/star.md#other-stars-other-laws-goldens-ladder-holds-plastics) is $\varepsilon=\pi/p+\pi/q+\pi/s-\pi$. For the [$(2,3,7)$ Hurwitz triangle](../plastic/two-and-three.md#why-is-the-flat-triangle-at-two-times-three), $\varepsilon=-\pi/42$ gives $\det A_{E_{10}}=-1$. The zero cases $(3,3,3),(2,4,4),(2,3,6)$ are also the parabolic triples of Arnold's $T_{p,q,s}$ singularities $x^p+y^q+z^s+cxyz$ (Arnold, Gusein-Zade and Varchenko, [*Singularities of Differentiable Maps* I](https://doi.org/10.1007/978-1-4612-5154-5)).

With $[k]=1+z+\dots+z^{k-1}$, $D_r=E_{r+3}$ is a polynomial identity. For hyperbolic $(2,3,r)$ tilings, $r\ge7$, $D_r$ is the unreduced denominator of the chamber growth series ([Kellerhals and Liechti, Theorem 2](https://arxiv.org/html/2008.10965v2#Thmtheorem2); [replay](../../research/phase/shell/growth.md#which-crossing-first-tells-a-finite-rung-from-plastic)). Chambers per crossing and stretch per lap share a Salem factor, not a clock. [Four mirrors](../../research/phase/shell/growth.md#what-do-four-mirrors-fill) give nine compact hyperbolic Coxeter tetrahedra, again with Salem growth rates.

Status: proved for every star; the tests check all sorted arms with $a\le4$, $b\le5$, $c\le8$ and $D_r$ at $r=7,9$.

```sh
cargo test --locked --offline --features experimental --lib closed_forms_match_the_ordered_cartan_law_and_determinant
cargo test --locked --offline --features experimental --example shell_growth closing_a_mirror_pair
```

## [Build a tree on a prescribed hub law](../ladder/higher-degree.md#which-cubic-units-are-stretches)

$$\begin{aligned}
g(y)&=(y-a)\prod_j(y-\ell_j)-\sum_i m_i\prod_{j\ne i}(y-\ell_j), &m_i&=-\frac{g(\ell_i)}{\prod_{j\ne i}(\ell_i-\ell_j)},\quad a=\sum_{g(y)=0}y-\sum_j\ell_j,\\
g(y)&=(y-4)(y-s-1)(y-t-1)-(t-s)^2, &\operatorname{disc}(x^3-tx^2+sx-1)&=(s^2-4t)(t^2-4s)+2ts-27.
\end{aligned}$$

The tree has a center of degree $a$ and $m_i$ hubs at level $\ell_i$, with $0<\ell_1<\dots<\ell_{d-1}$. Each connector joins the center to $k$ hubs of one level $\ell$; each of those hubs has degree $\ell-k+1$. The center needs room for $\sum_i\lceil m_i/\ell_i\rceil$ connectors. Weigh the center by $\prod_j(y-\ell_j)$ and a level-$i$ hub by $\prod_{j\ne i}(y-\ell_j)$. The outer rows of $A^2$ return $y$ times these weights; the center row falls short by $g(y)$. Positive integer counts put the largest root $y_+$ above all the levels, so the weights there are positive and $y_+=\mu^2$, the squared adjacency spectral radius. With no levels, $y_+=a$ directly.

The Coxeter stretch is **one** for $y_+\le4$. Only for $y_+>4$ is it the real $\lambda>1$ solving $\lambda+2+1/\lambda=y_+$. A single edge, the four-leaf star and the five-leaf star give $y_+=1,4,5$: their lifted quadratics are respectively $x^2+x+1$, $(x-1)^2$ and $x^2-3x+1$. Only the last expands. In the growing case the two color rounds on the Perron plane have determinant 1 and trace $\mu^2-2$ ([HARM.REFLECT](../../atlas/harm.md#tune-the-transition-at-fixed-rank)); $2I-A$ has eigenvalue $2-\mu<0$ there. This gives a plane of signature $(1,1)$ with boost $\ln\lambda$, one of the expanding directions bounded by [HARM.NULL](../../atlas/harm.md#harmnull--how-many-directions-can-expand).

The second displayed line is the cubic construction: $x^3g(x+2+1/x)$ is $p=x^3-tx^2+sx-1$ times its monic reversal. For integers $0<s<t$, the discriminant of $p$ is positive exactly when $s^2\ge4t$; the two levels straddle the middle root of $g$ and the center has room. The lift need not split this way: with one level, $g=y^2-5y+3$ lifts to the irreducible Salem quartic $x^4-x^3-x^2-x+1$. [`StretchTree::from_levels`](../../../src/experimental/star/witness.rs) returns the tree or a named refusal.

For a [connector with mixed hub leaf counts](../ladder/higher-degree.md#which-sextic-salem-numbers-are-tree-stretches), put $\varphi_K(y)=\sum_{v\in K}1/(y-e_v)$. Its contribution to the center gives
$$y-a=\sum_K \frac{\varphi_K(y)}{1-\varphi_K(y)},$$
counting every connector copy. Above all branch poles the weights are positive, so this root is the squared adjacency spectral radius. With $k$ hubs of equal excess $\ell-k$, the term reduces to $k/(y-\ell)$, recovering the level identity. [`ConnectorTree::from_cubic`](../../../src/experimental/star/connector.rs) solves the cleared equation modulo a monic cubic for up to two types of at most three hubs each. `ConnectorTree::new` builds a prescribed shape without either restriction.

Levels, mixed connectors and connectors hung below hubs are all one [branch recursion](../ladder/certificate.md): with $y$ on the hub class, 1 on the other and $-1$ on each edge, a hub's pivot $h_v$ is $y$ less its leaves less $\sum_K 1/c_K$ over its child connectors, and a connector's is $c_K=1-\sum_{u\in K}1/h_u$. A monic law's top root is the squared spectral radius exactly when every pivot below the center is positive there and the center's vanishes. [`BranchTree::carries`](../../../src/experimental/star/branch.rs) decides this in exact arithmetic for a law of any degree. Since the center equation $\sum_K k_K/c_K=y-\ell$ is linear in the copies, [`BranchTree::search`](../../../src/experimental/star/sieve.rs) finds every tree with at most two branch types at its center, and `BranchTree::search_three` every tree with three of which at most one is deeper, from the residues of $1/c_K$ modulo an irreducible law and a prime. No pivot decreases above the top root, so at the least integer $n$ no root exceeds, the center has $\ell+\sum_Kk_K/c_K(n)\le n$, which bounds every such search.

The slope of the center's pivot weighs a mode. With $M$ for $A^2$ on the hubs, $1/f(y)$ is the center entry of $(yI-M)^{-1}$, so [the center's share of the unit modes at an eigenvalue $\lambda$](../ladder/certificate.md#what-does-the-slope-of-the-center-equation-say) is $1/f'(\lambda)$ at a zero of the reduced $f$ and 0 elsewhere. At a zero that is a simple eigenvalue, with mode $u$, $f'(\lambda)=\sum_v u_v^2/u_c^2$. A full adjacency mode at $\pm\sqrt\lambda$ with $\lambda>0$ gives the center half that share.

Levels can fail from degree four on. For a nonreciprocal quartic $p=x^4-ux^3+vx^2-wx+1$ the law is $h=XY-(u-w)^2(y-4)$ with $X=(y-4)(y-u)+p(1)$ and $Y=(y-4)(y-w)+p(1)$, so $h(4)=p(1)^2$. The center's row increases between consecutive levels, so a level must lie strictly between any two roots of an irreducible law. At $(u,v,w)=(8,14,7)$ two roots lie between 4 and 5, and [its trees](../ladder/higher-degree.md#which-nonreciprocal-quartic-units-are-stretches) put hubs below hubs.

The counts of a level tree also meet the law's values at the levels. Let a monic $h$ of degree $d\ge2$ and trace $t$ divide the tree's law, with cofactor $q$. No level is a root of $h$, since $m_i>0$, and $m_i/h(\ell_i)=-q(\ell_i)/\prod_{j\ne i}(\ell_i-\ell_j)$ is a term of a divided difference over the levels, so
$$\sum_i\ell_i^k\,\frac{m_i}{h(\ell_i)}=\begin{cases}0,&k\le d-3,\\-1,&k=d-2,\\a-t,&k=d-1.\end{cases}$$
These $d$ equations never mention $q$, so they hold on every multiple of $h$ at once. At $k=0$ and $d\ge3$, a value $h(\ell_i)$ coprime to the values at the other levels divides $m_i$; with the center's room that [rules out every level tree for $(17,49,15)$](../ladder/quartic-obstructions.md#level-trees).

Status: proved in general; the tests check the named trees, each refusal, the pivot slope and the $(17,49,15)$ obstruction; exhaustive searches run only with `--release -- --ignored`.

```sh
cargo test --locked --offline --features experimental --lib star::witness
cargo test --locked --offline --features experimental --test cubic_stretches
```

## Read a tree's clock, form and marked center

Write $B$ for adjacency, $A=2I-B$ for the Cartan form, and $C(x)$ for the characteristic polynomial of one Coxeter lap. On a simply laced forest of rank $n=2d+r$, $r\in\{0,1\}$, write $\det(zI-B)=z^r Q(z^2)$. Then

$$C(x)=(1+x)^r x^d Q(x+2+1/x),\qquad C(1)=\det(2I-B)=\det A.$$

Each nonzero adjacency pair $\pm\sigma$ contributes one clock quadratic $x^2+(2-\sigma^2)x+1$; every zero contributes $x+1$. This follows by taking the two color rounds on each singular plane of the bipartite adjacency block. The forest matching law gives the same polynomial for the native reflection order. At $x=1$ this is just the adjacency polynomial at 2. On the connected $(1,2,c)$ ladder only one pair can cross $\sigma=2$: below it the leading plane rotates, at it the lap shears, above it the reciprocal pair expands and contracts.

A **marked read** contains more than those eigenvalues. On the hub color let $M=B^2|_{\rm hubs}$ and $1/f(y)=[(yI-M)^{-1}]_{cc}$ for a unit coordinate at the marked center. The weights of its visible modes are the residues $1/f'(\lambda)$ of the reduced response; their sum is one because $1/f(y)=1/y+O(1/y^2)$. A repeated eigenvalue gets one projector weight, not an arbitrary split among eigenvectors. The [nine-node replay](../ladder/certificate.md#what-does-the-slope-of-the-center-equation-say) gets $1/4+1/3+5/12=1$ and zero weight at the silent eigenvalue.

Do not carry the unity value unchanged to a new rank: on this ladder $C_n(1)=9-n$. A different quantity does survive contracting an edge of an unweighted tree: $\sum_i(\deg i-2)=-2$ by counting both ends of each edge. The merged vertex has degree $d_i+d_j-2$, so its charge is the sum of the two former charges. This says nothing about their mode weights.

**Limits.** A triangle has no two-color rounds: its adjacency eigenvalue $-1$ does not give the predicted quadratic $x^2+x+1$ in its ordered lap. Forgetting edge weights also fails: Cartan entries $-1,-2$ give $x^2+1$, not the unweighted edge's $x^2+x+1$ (symmetrizing gives weight $\sqrt2$; the weighted two-color calculation still works). Two disjoint copies of $E_{10}$ have $C(1)=(-1)^2=1$ yet still expand: the determinant sign alone does not count negative directions. Even the whole polynomial does not specify a marked state, edge set, or ancestry.

Status: proved for every simply laced forest; the tests check the unfolding, its limits and the nine-node weights.

```sh
cargo test --locked --offline --features experimental --test cubic_stretches clock_structure
cargo test --locked --offline --features experimental --test cubic_stretches pivots_slope
```

## [Tell a finite tree from its class matrix](../ladder/quartic-obstructions.md#the-class-matrix-determinant)

$$\det\bigl(I-uA+u^2(D-I)\bigr)=1-u^2,\qquad \det(I-uN)\,(1-u^2)^{k}=(1-u^2)^{L}(1+u)^{\ell}\det\bigl(I-uB+u^2(D_B-I)\bigr).$$

The first holds for every finite tree, with adjacency $A$ and degrees $D$: a leaf's row has diagonal 1 and one entry $-u$, and clearing it restores its neighbor's diagonal. It is [Bass's determinant formula](https://doi.org/10.1142/S0129167X92000357) where every closed walk turns back somewhere.

The second needs a nonnegative integer matrix $B$ on $k$ classes whose links run both ways and join all the classes. $B_{XY}$ counts the class-$Y$ neighbors of a class-$X$ node and $D_B$ holds its row sums; $L$ pairs of distinct classes are linked and $\ell$ classes are linked to themselves. $N$ acts on directed links, $N_{(X\to Y),(Y\to Z)}=B_{YZ}-[X=Z]$: the children by class of a class-$Y$ node under a class-$X$ parent. $B$ is the class matrix of a finite tree, split over **all** its nodes, exactly when $N$ is nilpotent, and exactly when $\det(I-uB+u^2(D_B-I))$ is $1-u^2$ or $1-u$. The tree is then the unfolding of $B$ from any class, and $1-u$ means one class holds both ends of its central edge. The classes are linked in a tree and every link has a 1 on one side.

The split must cover connectors and leaves as well as hubs. A split of the hubs alone by squared adjacency need not extend to them, and the determinant says nothing about it.

Status: proved for every finite tree and linked class matrix; interpolation in $u$ decides each determinant on every tree through eight nodes and its class matrix, the 106-node three-type tree and all 3,172 eligible matrices with entries up to 3 on one or two classes, or up to 2 on three classes.

```sh
cargo test --locked --offline --features experimental --test cubic_stretches tree_determinant
```

## [Write a tree's law on its leaves and branch points](../ladder/arms.md)

$$E\,\bigl(I-uA+u^2(D-I)\bigr)=(1-u^2)I,\qquad P(x)=(1-x)\det\Bigl(I_S-\frac{x}{1-x}E_SC_S\Bigr),\qquad x=u^2.$$

Both hold for every finite tree; nothing is claimed for a graph with a cycle. $E=(u^{d(i,j)})$ holds $u$ to the number of edges between two nodes, $S$ is the set of nodes of degree other than two, and $C=D-2I$ gives a leaf charge $-1$ and a branch point its degree less two. The first is [Bapat, Lal and Pati's](https://www.isid.ac.in/~rbb/distfinal.pdf) inverse of the exponential distance matrix. $P$ is the Coxeter law, $P(u^2)=\det((1+u^2)I-uA)$. Arm lengths enter only as exponents. For one hub with $d$ arms of $a_i$ further nodes,

$$P=\prod_i[a_i+1]\,\Bigl(1-(d-1)x+x(1-x)\sum_i\frac{x^{a_i}}{1-x^{a_i+1}}\Bigr),\qquad[k]=1+x+\dots+x^{k-1}.$$

On $0<x<1$ an arm at infinity drops its term from the bracket, and its $[a_i+1]$ tends to $1/(1-x)$, not to 1. So with $m$ arms at infinity the law tends to the reduced law over $(1-x)^m$: each receding leaf keeps the diagonal entry $1/(1-x)$ in the determinant. The reduced law is the determinant without those leaves, the reversed short-arm law for one, the reversed $k$-nacci law for two, and $1-(d-1)x$ for all $d$. It has the same zeros in $0<x<1$ as the limit, so the stretch and the threshold are unchanged. For real arms the bracket is a definition, not a tree. It has one zero in $0<x<1$ exactly when $\sum_i1/(a_i+1)<d-2$, and that zero moves down as any arm grows.

Status: proved for every finite tree; the tests check both displays exactly on every tree through nine nodes, the one-hub product on every sorted list of at most five arms of length at most 4, and both limits at infinity.

```sh
cargo test --locked --offline --features experimental --lib leaves_and_branch_points
cargo test --locked --offline --features experimental --lib leaf_at_infinity
```

## What acts on an integer lattice?

For a monic unit law of degree $d$ the companion advances a $d$-sample history on $\mathbb Z^d$ and has determinant $\pm1$. A factor $\Phi_k$ occupies $\varphi(k)$ dimensions per copy; repeats can introduce a shear, not a finite return of the whole history. The **Mahler measure** $M=\prod_{|\lambda|>1}|\lambda|$ counts each expanding eigenvalue with its multiplicity. It measures expanding volume per tick, not total signed volume (whose magnitude stays fixed) or the fastest single rate (the spectral radius). The [two-row strip](../ladder/strips.md) separates these measurements. A Salem law has one expanding direction, its contracting reciprocal, and turns of modulus one. Those turns are not cyclotomic factors. A given start or sensor can omit any of these modes.

| Identity blocks | Companion rank and finite turns | Growth of the law (not of a Newton orbit) |
|---|---|---|
| Turn addition/subtraction into powers; cut a whole into powers | Golden 2, plastic 3; no finite turns | Both Pisot shifts; the partitions are consequences, not new operators. |
| Match a pulse read and its derivatives | \(3m\), no finite turns | Integer delay on \(D^m\) is invertible. The raw Taylor-coordinate image has index \(23^{m(m-1)/2}\); forgetting an order reduces the rank by three. |
| Read a reciprocal station | 3 at integer charge; at zero, orders 1 and 3 | Depends on charge and direction. Supergolden and supersilver are Pisot; reversing a law inverts every eigenvalue. |
| One Newton step; mirror tick; two resets; shared landing | No companion for the nonlinear update or the sensor | The held cubic has the preceding rank-3 reading only when integral. |
| Balance two residuals | At $q=2$, rank 3, orders 1 and 2 (twice) | $M=1$ despite the possible shear. Generic real $q$ need not preserve an integer lattice. |
| Multiply landings; return in two ticks; list possible starts; change the origin; lock windows | No companion rank or cyclotomic order implied | Products, inverse images, affine conjugacies and nonlinear cycle periods are not polynomial spectra. |
| Advance, undo or double a cubic clock | 3 for integer $a,b$; factors depend on $a,b$ | Reverse inverts modes, stride two squares them. |
| Separate golden and plastic | 5 for the product; no finite turns | Two expanding modes, neither a single Pisot nor Salem residual. |
| Sum a plastic history | 3; no finite turns | Plastic; the alternating boundary weight is an observation, not an extra clock. |
| Compose odds; conserve rounded units; read skin or bulk | No companion rank or finite order | Maps of shares, allocations and geometry do not specify a time law. |
| Change a curved cut without changing the inherited shares | No companion or finite turn | Two commuting scales on named measures, not on the child geometry or its CDF. |
| Recover an oriented phase | Harmonic recurrence rank 2 at integral trace; orders 3, 4, 6 at trace −1, 0, 1 | Real unit phase alone need not be a root of unity. |
| Find the modes missed by path pickups | Euclidean site amplitudes; integer site labels | Moving a pickup changes its observation hyperplane, not the path evolution. |
| Read one fixed binary qubit port | Four real Hermitian coefficients; no companion | Qubit conjugation preserves the length of the traceless part. The observation and eight-site unitary do not prescribe an integer-clock law. |
| Read stretch invariants | No companion for the strain measurement | $N_0$ here reads invariants; it is not the linear zero-charge clock. |
| Balance dual laws into $E_n$; read the lattice regime | Rank $n$; [finite orders and multiplicities](../ladder/star.md#balance-the-dual-pair-rotation-unity-salem) depend on the delay | Finite through 8, shear at 9, Salem residual from 10. |
| Close the dual laws into a trace cubic | Product rank 6 at integer charge; trace coordinate degree 3 need not give a unit law | At plastic no finite turns; the sextic has multiple expanding modes, $M=\rho^2$. |
| Hold both charges and fold; read the Hessian | 3 for the integral unit cubic; not generically for its trace or Hessian | Factor-dependent. A Möbius turn permuting rests is not a finite spectral mode of the cubic. |
| Grow golden into plastic and Coxeter rungs | Star rank $1+a+b+r$; cyclotomic part depends on the arms | Long-arm limits depend on the fixed arms, not on rank alone. |
| Recover launches at doubled transit | No companion; a $2\times2$ matrix over $\mathbb Z[z]$ with determinant $\Delta$ | $\Delta/z^4$ has a causal integral inverse as a formal series. Finite nonnegative trains exist only if both numerators divide exactly by $\Delta$ with nonnegative quotients. |
| Find where a star stretches | Star rank $1+a+b+r$; Cartan determinant $qs+ps+pq-pqs$ | Finite below the floor, shear at it, Salem above; $\lambda<2$ on every finite star. |
| Tune a weighted star to its parabolic threshold | Real color plane of rank 2; no generic integer lattice | The critical unit pair is one nontrivial shear block. The rest of the star is not specified by that plane. |
| Bound a refined word's count error | Incidence matrix of alphabet size; unimodular for the seven tabled words | Contraction suffices for bounded error. The quintic cycle gives $\Theta(\log N)$; the sextic's expanding projection gives $\Theta(N^\gamma)$. A neutral mode can also cancel. |
| Read a star's determinant as triangle area | Star rank $1+a+b+r$; the chamber has that rank, not the triangle's | The sign of the excess distinguishes finite, affine and Lorentzian. For $r\ge7$ the hyperbolic $(2,3,r)$ chamber growth shares the $E_{r+3}$ Salem factor. |
| Read a refined point set's diffraction | No companion; the Fourier sum is a reading | Pure point for these infinite sets by cited theorems. Intensity forgets orientation and, for homometric sets, more. |
| Refine a plastic pulse | Registers of rank $\varphi(m)$: 1, 2, 2, 4 for $\Phi_2,\Phi_4,\Phi_6,\Phi_{10}$, with finite turns of those orders | At most $(2k+1)^r$ points after $k$ edits. Uniform walks return surely in ranks 1 and 2, with probability below one in rank 4. |
| Refine a super-ratio pulse | 3 for the cubic step; the refined renewal laws add $\Phi_2$ and $\Phi_6$ | Pisot growth $w$. The refined reads are finite turns of the arrival tape, not of the cubic. |

[`experimental::unit_law::read`](../../../src/experimental/unit_law.rs) takes coefficients in ascending order and removes cyclotomic factors by exact monic division. Which orders can fit degree $r$? For the $j$ distinct primes $p_i$ of an order $n$, sorted from $i=1$, we have $p_i\ge i+1$. Hence $\varphi(n)\ge\prod_i(p_i-1)\ge j!$ and $n/\varphi(n)=\prod_i p_i/(p_i-1)\le j+1$. Only orders through $(k+1)r$ need checking, where $k! \le r < (k+1)!$. At degree two this includes order six, not just orders one and two.

The reader returns what remains as `residual_factor`, ascending and monic, with repeated factors kept and `[1]` for a law made only of turns. `period()` on a `Reading` or on `Factors` gives the least common multiple of the turn orders. After that many laps, every root of unity among the law's roots has returned. It is $1$ with no turns, and it refuses rather than overflow. Equal coefficient vectors mean equal **entire** noncyclotomic parts; unequal vectors can still share a factor. A finite search that finds no match does not rule one out elsewhere. Close stretches prove nothing, and agreement does not make one group a subgroup of the other. For a reciprocal remainder, substitute $y=x+1/x$ and count real trace roots by Sturm variations. For a nonreciprocal remainder the Schur–Cohn form counts exterior zeros by negative inertia when nonsingular. Exactly one exterior root, real positive, and all others strictly interior characterizes a Pisot residual; any additional integral unit factor entirely on or inside the circle would have been cyclotomic ([Kronecker](https://doi.org/10.1515/crll.1857.53.173)). A singular form has a common reciprocal divisor and cannot certify a nonreciprocal Pisot law. Arithmetic exhaustion is reported separately, never as “other”. Only the log Mahler reading is numerical: Graeffe iteration squares the moduli, with rescaling at each round. See [the quintic split](../../atlas/harm.md#harmread--a-reading-that-cannot-tell-a-turn-from-its-mirror-image) for a replay.

On seven test laws the exponential of that estimate differs from the reference Mahler measure by less than $2\times10^{-8}$ in absolute value; the spectral classification does not use that tolerance.

A tree polynomial is not a tree: the two nonisomorphic 24-node quartic witnesses even have the same Coxeter polynomial. For a [hub law with positive integer level counts and room at the center](../ladder/higher-degree.md#which-cubic-units-are-stretches), [`StretchTree`](../../../src/experimental/star/witness.rs) supplies one actual tree as edges. The certificate identifies its squared adjacency radius; only above four does that give a stretch greater than one. Equality of polynomial factors alone does not identify the graph.

The sign at one can avoid a root count. A nonconstant monic residual $p$ of Pisot or Salem type has exactly one real root above one, of multiplicity one, so $p(1)<0$. Every nonreal pair contributes a positive squared modulus. Thus $p(1)>0$ certifies `Other`; a negative sign alone certifies neither class. On all 2,050 [24-node trees with four expanding pairs](../ladder/higher-degree.md#how-many-nodes-does-a-higher-degree-need), the residual has positive sign, and `read` returns its turns and remaining factor without a Sturm calculation. The `no_thirty_node` release replay compares both outputs with independent exact division.

**Which digits can a display claim?** The seven comparisons concern $M$, not $\log M$, and are not an error bound. For a monic polynomial of degree $d$, after $k$ exact Graeffe squarings the scaled log coefficient one-norm overestimates $\log M$ by at most $d\log(2)/2^k$. That bound does not include rounding when converting integer coefficients, cancellation in a squaring, rescaling, or the final logarithm. Treat `log_mahler_estimate` as an estimate, not a six-place certificate.

For a certified Pisot or Salem residual with a single positive exterior root, that root **is** $M$; cyclotomic factors do not contribute. Bracket it by opposite polynomial signs at rationals $1<a<b\le2$, evaluated after clearing denominators. To certify **$\log M$**, enclose the logarithms of both endpoints. For each endpoint $x$, put $u=(x-1)/(x+1)\le1/3$. Sum $2\sum_{j=0}^{11}u^{2j+1}/(2j+1)$ with outward rounding; the positive remainder is at most $2u^{25}/(1-u^2)$. Print a rounded value only if the entire enclosure lies strictly inside its rounding bin.

For $x^2-x-1$, the bracket $[1.61803398,1.61803399]$ certifies $\log M=0.481212$ to six decimal places. The wider $[1.61803,1.61804]$ certifies no such rounding. The [shared Salem quartic](../../research/phase/salem/ladders.md#a-shared-quartic-that-spins-and-scales-a-point) similarly has $1.72208380<M<1.72208381$. Replay `log_mahler_digits` for the exact endpoint signs, integer-rounded logarithm bounds and independent trace-formula check. For a law with several exterior roots, a bracket for just the largest root does not certify its Mahler measure.

**What can the checked reader classify on three-arm stars?** Every sorted positive triple with $a+b+c\le64$ is read, through rank 65. With arms at most 21 this includes all 1,744 growing stars; with arms at most 12 the 364 classifications are 18 cyclotomic and 346 Salem. No law in this family is refused. This is an exhaustive measurement on the accepted stars, not a rank cutoff for other laws.

At $(1,8,12)$ the law has no cyclotomic factors. Its degree-eleven trace polynomial exhausts the checked Sturm calculation before content reduction. A second exact certificate uses signs instead of remainders: opposite signs on ten disjoint intervals in $[-2,2]$ force ten distinct roots, and a negative value at 2 forces the eleventh above 2 because the trace polynomial is monic. The signs come from outward-rounded integer intervals; ambiguous signs are skipped. Too few sign changes prove nothing and the reader still refuses. Independently, the last pivot of the star's Cartan form is $1/(a+1)+1/(b+1)+1/(c+1)-1$; its negative sign here confirms growth, but is not used to classify the polynomial.

Status: proved for the reader's certificates; the star census is an exhaustive measurement over $a+b+c\le64$.

```sh
cargo test --locked --offline --features experimental --lib unit_law::tests
cargo test --release --locked --offline --features experimental --lib no_thirty_node -- --ignored
```

[All mathematical identities](README.md)
