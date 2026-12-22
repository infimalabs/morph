# Which stretches can an unweighted tree reach?

A tree's stretch is the spectral radius of its Coxeter element. Growing one path from a fixed node gives a ladder whose stretches climb to a ceiling. The [star ladder](star.md#other-stars-other-laws-goldens-ladder-holds-plastics) tabulates the three-arm ceilings, the roots of the short-arm laws $P_{a,b}$. Write $G=x^2-x-1$ for golden's law. From golden up [every number is a limit](#above-golden-every-number-is-a-limit) of tree stretches, so what a ladder adds there is an integer law for the approach.

## Can three arms pass 2?

**Why supersilver cannot occur on three arms, even as a limit.** On any finite unweighted three-arm tree give each vertex at distance $d$ from the hub weight $h=2^{-d/2}$. Its neighbors' weights sum to $(3/\sqrt2)h$ at the hub and internal vertices, but strictly less at each tip. Taking the inner product with the positive Perron vector of adjacency gives $\mu<3/\sqrt2$. For a growing bipartite Coxeter element, $\mu=\sqrt\lambda+1/\sqrt\lambda$, strictly increasing for $\lambda>1$. Thus $\lambda<2$ on every finite three-arm tree and any limit of them is at most $2$. Supersilver solves $x^2(x-2)=1$, so neither it nor its reciprocal can be the expanding or contracting rate of these trees.

Replay `cargo test --locked --offline --features experimental --lib three_affine_floors_and_one_shared_stretch` for the adjacency check on the three growing families.

The bound is about three arms, not every tree or every reciprocal integer law. A second branch node already [reaches supersilver](#which-tree-reaches-supersilver). Tuning three real hub couplings can also [match its limiting rate](../../research/phase/salem/ladders.md#which-ladder-can-reach-supersilver) without realizing its integer law.

Maximum degree three alone does not keep the stretch below 2. Give a hub three neighbors, each with two leaves. The weights $\mu^2-2$ on the hub, $\mu$ on its neighbors and $1$ on the leaves form an eigenvector exactly when $\mu(\mu^2-2)=3\mu$. Being positive, it is the Perron vector, so $\mu=\sqrt5$ and $\lambda+1/\lambda=3$: the stretch is $\phi^2$. [Dong and Zhang](https://arxiv.org/abs/2504.06617) characterize exactly which adjacency spectral radii a tree of maximum degree $r$ attains, by the pendant recursion $q=\mu-\sum_i1/q_i$. For integers $k,r\ge2$ they show that $\sqrt{k}$ is attained at maximum degree $r$ exactly when $k/4+1<r\le k$. Their theorem concerns attained radii, not limits, so it decides none of the ceilings below.

**At maximum degree three, the smallest tree with adjacency spectral radius $\sqrt5$ has ten vertices and is unique up to isomorphism at that order.** The unlabeled trees with every degree at most three number $1,1,1,2,2,4,6,11,18,37$ on $1$ to $10$ vertices; adding a leaf to each smaller tree reaches them all. Among those trees only the one above has largest adjacency eigenvalue $\sqrt5$, and every smaller one has $\mu<\sqrt5$. Each decision is exact: $\sqrt5$ is the radius exactly when $5$ is a root of $\det(yI-A^2)$ and no root lies above it. Descartes' rule on that polynomial shifted by $5$ counts the roots above five exactly because all roots are real; its initial zero coefficients give the multiplicity at five. A larger degree lowers the order: the five-leaf star reaches $\sqrt5$ on six vertices, and degree four first does on nine, in four trees, including the spider with four two-node arms. The factor $y-5$ alone does not decide the radius. Join the centers of two five-leaf stars through a new vertex: opposite star eigenvectors give $\sqrt5$, yet $\mu>\sqrt5$, since the tree properly contains a five-leaf star. Replay `root_five_needs_ten_vertices_at_degree_three`.

**Maximum degree $r\ge3$ keeps the stretch below $(\sqrt{r-1}+\sqrt{r-2})^2$, and no smaller bound holds.** Root the tree anywhere and give each vertex at depth $d$ the weight $h=(r-1)^{-d/2}$. A non-root vertex with $c\le r-1$ children has neighbor sum $(\sqrt{r-1}+c/\sqrt{r-1})h\le2\sqrt{r-1}\,h$. At the root the sum is at most $r/\sqrt{r-1}\le2\sqrt{r-1}$, and at a leaf it is strictly less. As above, $\mu<2\sqrt{r-1}$, the classical bound that Dong and Zhang quote. Since $\sqrt{r-1}\pm\sqrt{r-2}$ solve $x+1/x=2\sqrt{r-1}$, the stretch is below $(\sqrt{r-1}+\sqrt{r-2})^2$; at $r=3$ that is silver squared, $3+2\sqrt2$. Complete $(r-1)$-ary trees approach it. Their Perron vector is constant on levels. On level indicators scaled by $(r-1)^{-j/2}$, adjacency is $\sqrt{r-1}$ times the path on the $D+1$ levels, so depth $D$ gives $\mu=2\sqrt{r-1}\cos(\pi/(D+2))$. For $r=2$ the same bound reads $\mu<2$, and every finite path has stretch exactly $1$, as below. Replay `complete_binary_trees_approach_the_degree_three_bound` for depths 1 to 12.

**A quadratic number above one is a tree's stretch exactly when it is a unit of norm one**, a root of $x^2-tx+1$ with an integer $t\ge3$: $\phi^2$ is one; golden and the other metallic means never are. With $k=t+2$, its trees can have maximum degree $r$ exactly when $(t+6)/4<r\le t+2$. [The quadratic page](quadratic.md) proves both and builds a witness for each $r$. In [the first cubic case](higher-degree.md#can-a-stretch-be-cubic), one 18-node tree carries the square of the heptagon's long-diagonal ratio, and no smaller tree carries any cubic stretch. [The cubic stretches](higher-degree.md#which-cubic-units-are-stretches) are exactly the top roots of $x^3-tx^2+sx-1$ for integers $0<s<t$ with $s^2\ge4t$. [Nonreciprocal quartic stretches](higher-degree.md#which-nonreciprocal-quartic-units-are-stretches) include a three-parameter family of units and all 298 candidates through trace 16; whether every candidate is one is open.

At traces 17 and 18, 283 of 286 [nonreciprocal quartic candidates](higher-degree.md#which-nonreciprocal-quartic-units-are-stretches) have trees. The open laws are $(17,24,10)$, $(18,46,17)$ and $(18,52,17)$.

Given class sizes and neighbor counts for **all vertices**, [balance and the tree edge budget](../trees.md) suffice to rebuild the tree by adding leaves. Counts on the hubs alone are a different problem.

### When do different stars have the same stretch?

For every $k\ge4$, the stars $A=T(1,k,k)$ and $B=T(2,2,k-1)$ have **the same expanding root**, not just nearby numerical heights. The proposed third star $C=T(1,k-1,2k-2)$ shares it **only at $k=4$**. The trees need not have the same rank or the same periodic modes.

Write $[m]=(x^m-1)/(x-1)$, $u=x^k$, $g=x^2-x-1$ and $h=x^2+x-1$. Substitution in the [star Coxeter polynomial](../../../src/experimental/star.rs) gives the three monic laws $P_A,P_B,P_C$:
$$P_A=[k+1]F_k,\qquad P_B=[3]F_k,\qquad (x-1)F_k=xg u+h,$$
$$x(x-1)^2P_C=g u^3+x u^2+x^2u-xh.$$
The factors $[m]$ contain only roots of unity. No irreducibility assumption on $F_k$ is needed. At $k=4$, $F_4=x^6-x^4-x^3-x^2+1$ and $P_C=[6]F_4$.

Conversely, at a common root $x>1$, $h>0$ and $xg u=-h$, so $g\ne0$. Substitute $u=-h/(xg)$ in the last numerator and multiply by $(xg)^3$. The result factors as $-(x-1)^2ghF_4$. Thus any shared stretch must already be the unique root of $F_4$ above one. Extending the long arm of $B$ strictly increases its adjacency spectral radius by Perron–Frobenius (the old tree is a proper connected principal subgraph), hence strictly increases its Coxeter stretch. It cannot return to that root. For an exact separation at $k=5$, $P_A(47/31)>0>P_C(47/31)$; each has just one root above one and is negative at unity. Replay `shared_star_families`.

**Four identities behind the star picture.** Use exponents one greater than arm lengths: let $F(s,d,t)=(x-1)^3P_{T(s-1,d-1,t-1)}$. With $(A,B,C)=(x^s,x^d,x^t)$ the star law, after clearing its three path denominators, reads
$$F=(x-2)ABC+AB+AC+BC-x(A+B+C)+2x-1.$$
Set $G(s,d)=(x-2)x^{s+d}+x^{s+1}+x^d-2x+1$. Substitution in the preceding polynomial gives:

- Put $C=B$ and collect powers of $B$: $F(s,d,d)=(x^d-1)G(s,d)$. Interchanging $x^{s+1}$ and $x^d$ gives $G(s,d)=G(d-1,s+1)$.
- Put $C=xAB$: $F(m,n,m+n+1)=(AB-1)G(m,n+1)$. Together these give the three stars $T(a,k,k)$, $T(k-1,a+1,a+1)$ and **$T(a,k-1,a+k+1)$** ($a\ge1$, $k\ge2$), with the same factor $G(a+1,k+1)$ away from roots of unity. At $a=1$ the third long arm is $k+2$, not $2k-2$; they agree only at $k=4$.
- With $u=x^t$, multiplying $G(t,t+1)=(x-2)xu^2+2xu-2x+1$ by $u+1$ gives $G(t-1,2t+2)$. Thus the two repeated-arm stars from the first identity share the expanding factor whenever they grow ($t\ge3$ gives positive arms).
- With $u=x^k$, substitute $(A,B,C)=(x^2,u,x^4u^2)$ and $(x^2,xu,x^2u)$ into $F$. Collecting in $u$ gives $F(2,k,2k+4)=(x^{k+1}+1)F(2,k+1,k+2)$: $T(1,k-1,2k+3)$ and $T(1,k,k+1)$ have exactly the same factors except for the displayed turn factor ($k\ge2$).

These are polynomial equalities even for finite and affine stars. The factors $x^j\pm1$ have no root above one; in particular, clearing $(x-1)^3$ adds no growth. The identities neither require the shared factor to be irreducible nor classify all coincidences.

## Which ceilings lie below golden?

**Below golden the one-node ceilings are the only limits of distinct tree stretches.** With a one-node arm the short-arm law is $P_{1,b}=x^{b+1}-(1+x+\dots+x^{b-1})$, since $(x-1)P_{1,b}=x^bG+1$. In [Hoffman's theorem](https://doi.org/10.1007/BFb0067367), the adjacency limit points below $\sqrt{2+\sqrt5}$ are $\sqrt{\beta_b}+1/\sqrt{\beta_b}$ for $b\ge1$, where $\beta_b$ is the root of $P_{1,b}$ at or above one. The first adjacency limit, $2$, is approached by paths from below: all their Coxeter stretches are **the same** value $1$. Only for $\mu>2$ does the growing stretch satisfy $\mu=\sqrt\lambda+1/\sqrt\lambda$ with $\lambda>1$. Thus the tree stretch limits below golden start at $b=2$: plastic, Narayana's $1.46557$, $1.53416$, $1.57015,\dots$, attained as ceilings of $T(1,b,r)$. They climb to golden, the $(2,2)$ ceiling.

The gaps between these ceilings hold Pisot numbers that no tree reaches. Every Coxeter eigenvalue of a tree satisfies $\lambda+1/\lambda=\mu^2-2$ for a real adjacency eigenvalue $\mu$, so it is a positive real number or lies on the unit circle. The conjugates of a stretch are eigenvalues too. [MathWorld's table of the smallest Pisot numbers](https://mathworld.wolfram.com/PisotNumber.html) begins $1.32472$, $1.38028$, $1.44327$, $1.46557$, $1.50159$, $1.53416$. The ceilings are the first, fourth and sixth entries. The second, $x^4-x^3-1$, has nonreal conjugates of modulus $0.9404$. The third, $x^5-x^4-x^3+x^2-1$, has them at $0.9336$ and $0.8915$, and the fifth, $x^6-x^5-x^4+x^2-1$, at $0.9628$ and $0.9220$. So no finite tree stretches by any of the three. Each lies strictly inside a gap between Hoffman's points, so no sequence of trees approaches it either. Of the Pisot [lag laws](../../research/phase/rauzy-tiles.md#which-lag-laws-give-a-tile) $x^k-x^{k-1}-1$, golden ($k=2$), Narayana ($k=3$) and plastic beside the sixth turn ($k=5$) are tree ceilings, and $k=4$ is the one no tree reaches. Replay `cargo test --locked --offline --features experimental --lib the_one_node_ceilings_are_hoffmans_limit_points` for the polynomial identity through $b=63$, the climb through $b=40$, the adjacency reading of golden and the three gaps.

### Above golden every number is a limit

[Shearer](https://doi.org/10.1016/0024-3795%2889%2990449-7) answered Hoffman's question: every real number at least $\sqrt{2+\sqrt5}$ is a limit of adjacency spectral radii of graphs. His sequences are caterpillars, trees whose nodes all lie on one path or next to it ([Belardo, Oliveira and Trevisan](https://arxiv.org/abs/2405.06091)). The increasing stretch coordinate carries this interval onto $[\phi,\infty)$.

Let $T$ be the closure of the set of tree stretches. [McMullen, Theorem 1.1](https://people.math.harvard.edu/~ctm/papers/home/text/papers/cox/cox.pdf) gives a gap: a Coxeter element has spectral radius $1$ or at least Lehmer's number $1.17628\ldots$. Thus $1$ is isolated in $T$. Removing isolated points once leaves $T'=\{\beta_b:b\ge2\}\cup[\phi,\infty)$. Removing them again leaves $T''=[\phi,\infty)=T'''$: the Hoffman ceilings accumulate only at golden. The closure has Cantor–Bendixson rank **two** (first stable derivative), not an empty second derivative. The interval is its perfect kernel. Compare the [Pisot set, which has no perfect kernel](../../research/handbook/scales.md#how-many-times-can-a-pisot-limit-be-a-limit).

### Which ceilings are fusion dimensions?

**Golden is a fusion dimension. Finite tree stretches approach it but never attain it.** A nonzero fusion object of Frobenius–Perron dimension below 2 has dimension $2\cos(\pi/n)$, the spectral radius of its fusion matrix ([Edie-Michell, §2](https://arxiv.org/abs/1810.05717)). Golden is $2\cos(\pi/5)$: the Fibonacci anyon $\tau$ with $\tau\otimes\tau=1\oplus\tau$ has fusion matrix $\begin{pmatrix}0&1\\1&1\end{pmatrix}$. A periodic ring of $L$ of them has a fusion space of dimension $F_{L-1}+F_{L+1}$, the Lucas number; its basis labels each link $1$ or $\tau$, and every $1$ has $\tau$ on both sides ([Feiguin et al.](https://arxiv.org/abs/cond-mat/0612341)).

Every conjugate of $2\cos(\pi/n)$ is real. The cubics of plastic and Narayana are irreducible (neither has a rational root) and have discriminants $-23$ and $-31$, respectively. Each therefore has a nonreal conjugate pair. Directly: a cubic $2\cos(\pi/n)$ needs Euler's totient of $2n$ to be 6, so $n$ is 7 or 9, and those laws are $x^3-x^2-2x+1$ and $x^3-3x-1$, with discriminants 49 and 81.

The only positive fusion dimensions below golden are $1$ and $\sqrt2=2\cos(\pi/4)$. The latter lies strictly between the consecutive ceilings plastic and Narayana: at $\sqrt2$ their cubics take the values $\sqrt2-1>0$ and $2\sqrt2-3<0$. Thus golden is the first **nontrivial** ceiling that is a fusion dimension.

Replay `cargo test --locked --offline --features experimental --example pump_entry fusion_dimension` for $D_n+2$ at $n=5,7,9$, where $D_n(2\cos\theta)=2\cos n\theta$: it factors as $(x+2)$ times the square of golden's law, the square of the seventh's cubic, and $(x-1)^2$ times the square of the ninth's cubic, respectively. The replay also checks the ring counts through $L=20$, the four discriminants and the place of $\sqrt2$.

## Do third-turn mirrors change the stretch?

**No; they turn it by a sixth.** Give each node a mirror that multiplies its own root by $\omega=e^{2\pi i/3}$ and fixes the complex hyperplane orthogonal to that root. Take a Hermitian form with unit roots in which neighbours overlap with squared size $1/3$, as neighbouring [Witting rays](lattice.md#one-third-turn-gives-four-complex-coordinates) do. Flip one colour class $u$, then the other, $w$. A mirror with multiplier $\zeta$ replaces a node's value by $\zeta$ times itself minus $s=1-\zeta$ times its overlaps. An eigenvector of the lap with eigenvalue $x$ therefore satisfies $(x-\zeta)^2u=s^2x\,BB^*u$, where $B$ holds the overlaps between the classes. On an adjacency value $\mu$, $BB^*$ acts as $|c|^2\mu^2$, where $|c|^2$ is the squared overlap:
$$\frac x\zeta+\frac\zeta x=2+\frac{s^2|c|^2\mu^2}{\zeta}.$$
Two-way mirrors, $\zeta=-1$ with $|c|^2=1/4$, give this page's $\lambda+1/\lambda=\mu^2-2$. Third-turn mirrors have $s^2=-3\omega$ and $|c|^2=1/3$, so $x/\omega+\omega/x=2-\mu^2$ and $x=-\omega\lambda=e^{-i\pi/3}\lambda$.

**Every ceiling returns at the same arm lengths.** No eigenvalue changes size, so the arms $(1,2,r)$ still climb to plastic, $(1,3,r)$ to Narayana's number and $(2,2,r)$ to golden, and $E_{10}$ stretches by Lehmer's number; each lap adds a sixth turn. On a rotating lap the two turns add. The four-node path's two-way lap turns by fifths, so its third-turn lap turns by $1/5-1/6=1/30$. Its exponents $1,7,13,19$ out of 30 are the ones the [third turn of $E_8$](lattice.md#one-third-turn-gives-four-complex-coordinates) keeps for the Witting group. The three-node path gives $1/4-1/6=1/12$ and the Hessian exponents $1,4,7$ of $E_6$.

Replay `cargo test --locked --offline --features experimental --example pump_entry third_turn` for exact laps over the Eisenstein integers. The coupling $1/(1-\bar\omega)$ keeps every entry in $\mathbb Z[\omega]$. On the stars $(1,2,r)$ for $r\le9$, on $(1,3,r)$, $(2,2,r)$, $(2,3,r)$ and $(3,3,r)$ for $r\le6$, and on paths of up to 12 nodes, the $m$th power of the third-turn lap has trace $(-\omega)^m$ times the two-way trace. The replay also checks the exact orders 12 and 30 on the three- and four-node paths.

## What does a negative arm length give?

**A forest, then a pair that never closes, then turns or spirals, never a boost.** The rung $E_n$ is the star $T(1,2,n-4)$. Growing its long arm obeys the leaf recursion $C_{r+1}=(x+1)C_r-xC_{r-1}$, which also runs backward. Its two modes are $1$ and $x^r$, so the ladder identity $(x-1)E_n=x^{n-2}F+R$, with $F=x^3-x-1$ and $R=x^3+x^2-1$, continues to every integer $n$:

- **Long arm $-1$** ($n=3$) removes the hub: $E_3=(x+1)(x^2+x+1)$ is the law of the separate arms $A_1$ and $A_2$.
- **Long arm $-2$** ($n=2$): $F+R=(x-1)(2x^2+3x+2)$. It is the only rung with leading coefficient 2, so no integer lap has it. Two mirrors joined by a link of squared strength $1/2$ do: their lap turns by $\theta$ with $\cos\theta=-3/4$ and never closes, since a root of unity has a monic integer law.
- **Long arm $-k$ for $k\ge3$** ($m=2-n\ge1$, $k=m+2$): $x^mE_n=Q_m$ with $(x-1)Q_m=F+x^mR$. This is a monic palindromic integer law of degree $k$, and $Q_m(1)=9-n$ continues the ladder's value at unity.

The rank, read as the degree after clearing negative powers of $x$, is a **V**: $r=2+|a+2|$ for long arm $a$. The arms $a=r-4$ and $-4-a=-r$ therefore have the same rank. For $r\ge3$ their laws satisfy
$$
(x-1)E_r=x^{r-2}F+R,\qquad (x-1)Q_{r-2}=x^{r-2}R+F.
$$
The reflection of the arm swaps the two cubics, not the roots of the two rungs. Its fixed arm is $a=-2$: at rank two the exponent vanishes and both numerators are $F+R$.

**No backward rung boosts.** No $Q_m$ has a real root outside $[-1,1]$. For $x>1$, $R(x)>0$ gives $(x-1)Q_m>F+R=(x-1)(2x^2+3x+2)>0$. For $x=-y<-1$ with $m$ even, $F(-y)$ and $y^mR(-y)$ are both negative. With $m$ odd, $F+x^mR=y^m(y^3-y^2+1)-y^3+y-1\ge(y-1)^3(y+1)>0$. By Kronecker's theorem, a $Q_m$ that is not a product of cyclotomic polynomials has a root off the unit circle, and that root cannot be real. Its expanding roots therefore come as $z,\bar z$, with $1/z$ and $1/\bar z$ contracting: a stretch that also turns.

In [spacetime terms](growth.md#what-do-the-first-shear-and-boost-move), this needs two time directions. Let a lap keep a nondegenerate symmetric form, with $Tv=\lambda v$ and $Tw=\mu w$ where $|\lambda\mu|>1$. Then $B(v,w)=\lambda\mu B(v,w)$ forces $B(v,w)=0$, so the expanding vectors span a plane on which the form vanishes, and the form has at least two negative directions. A forward rung from $E_{10}$ on has one real expanding root, one time direction and a real boost. A backward rung that stretches has a spiralling boost in two time directions.

The stretch tends to $\sqrt\rho$. Fix a radius $s>\sqrt\rho$. The roots of $R$ are $1/\rho$ and a complex pair of modulus $\sqrt\rho$, the inverses of plastic's conjugates. On $|x|=s$, $x^mR$ therefore eventually outgrows $F$, and by Rouché all $m+3$ roots of $F+x^mR$ lie inside the circle. Around each root of $R$ outside the unit circle, the same comparison on a small circle places a root of $Q_m$ there. The limit pair is the inflation $1/\beta$ of the [plastic Rauzy tile](../../research/phase/rauzy-tiles.md#two-substitutions). That tile splits into a copy of itself multiplied by $\beta$ (shrunk by $|\beta|=\rho^{-1/2}$ and turned by $139.67^\circ$) plus one smaller piece, and $1/\beta$ carries the copy back onto the whole tile. As a map of the plane, $z\mapsto z/\beta$ is a loxodromic Möbius map. Its multiplier $1/\beta$ has modulus $\sqrt\rho\approx1.1510$ and argument $-139.67^\circ$, neither real nor of modulus one, so the map is neither a pure stretch nor a pure turn, and its orbits run along logarithmic spirals about $0$ and $\infty$.

**The two ends attain two different Pisot minima.** Forward, $x^{n-2}F$ outgrows $R$ outside the unit circle. The expanding root of $E_n$ [tends to $\rho$](growth.md), the least real Pisot number ([Siegel, 1944](https://doi.org/10.1215/S0012-7094-44-01152-X)). Backward, $R=-x^3F(1/x)$ has as roots the inverses of plastic's roots. If $w,\bar w$ are its nonreal conjugates in $F$, then $\rho w\bar w=1$. The limiting roots $1/w,1/\bar w$ have modulus $\sqrt\rho$, the least modulus of a complex Pisot number ([Chamfy, 1958](https://doi.org/10.5802/aif.78); [Garth, 2003](https://doi.org/10.1016/S1631-073X%2803%2900236-X)). Negating this pair gives the nonreal roots of $z^3-z^2+1$ in the convention with nonnegative real part; [other minimizers](../../research/phase/morphic-numbers.md#the-five-solutions) have the same modulus. The limiting logarithmic stretch is $\ln\rho$ forward and $\tfrac12\ln\rho$ backward.

**The finite rungs are different from their limit.** For each non-returning $Q_m$ through $m=62$, the replay below counts just one expanding conjugate pair and strips all cyclotomic factors by exact division. The remaining factor is the minimal polynomial of either expanding root: real coefficients put both roots in the same irreducible factor, and any other monic factor with no root outside the circle is cyclotomic by Kronecker. This residual is reciprocal and has degree at least six. Only four roots lie off the circle, so at least two *conjugates* of the expanding root lie on it. That is the complex analogue of a Salem number, not a complex Pisot number. The degree and conjugate check here is finite; the limit argument does not extend it to all $m$.

**Can several laps cancel the turn and leave a pure stretch?** No on the expanding plane of every nonreturning rung through $m=62$. Write $z=r e^{i\theta}$ for its upper expanding root. Some power of $z$ is real exactly when $\zeta=z/\bar z=e^{2i\theta}$ is a root of unity; a further square would make that real power positive. Suppose $\zeta$ has order $k$. Every automorphism of the splitting field fixing $z$ sends $\bar z$ to another root of modulus $r$, since it sends $\zeta$ to a root of unity. It cannot send $\bar z$ to $z$, and there are just two expanding roots. It therefore fixes $\bar z$. Thus $\zeta\in K=\mathbb Q(z)$ and $\varphi(k)\le [K:\mathbb Q]$.

The replay gets a stronger order bound without powering the lap. For each odd prime $p$ where the residual has a simple root modulo $p$, Hensel's lemma lifts that root to $\mathbb Q_p$, embedding $K$ there. Roots of unity in $\mathbb Q_p$ inject into $\mathbb F_p^\times$ (the kernel $1+p\mathbb Z_p$ is torsion-free for odd $p$). Hence $k$ divides $p-1$ for **each** such witness. At every one of the 56 stretching rungs, primes at most 101 give gcd **2**. Order 1 is impossible since $z$ is nonreal. Order 2 would give $\bar z=-z$, forcing the even-degree minimal polynomial of $z$ to be even; in each case it has a nonzero odd coefficient. At the six returning controls the residual is 1 instead: every eigenvalue has finite order. This is a spectral statement, not a test for Jordan blocks. The finite certificate makes no claim for $m>62$.

The closest measured fraction of a half turn on those 56 rungs, among denominators up to 400, is $142/183$ at $m=62$: $\theta/\pi=0.775956283536$, about $6.17\times10^{-10}$ **below** it. The denominator is not arbitrary: the limiting angle already misses that fraction by only $1.1553\times10^{-6}$. Any *different* reduced fraction with denominator at most 400 is at least $1/(183\cdot400)$ from $142/183$, so it cannot be closer to the limit. The finite-rung shift nearly cancels the limiting error; the exact order certificate rules out a 183-lap resonance, or one at any later multiple. The [backward replay](#what-does-a-negative-arm-length-give) checks the prime witnesses separately from the numerical nearest-fraction search.

**A spiral is a boost on one side and a turn on the other.** Let a lap with such a law keep a nondegenerate symmetric form $B$, and write $z=re^{i\theta}$. The real span $V$ of the eigenvectors for $z,\bar z,1/z,1/\bar z$ is orthogonal to every other eigenvector, since $B(v,w)=\lambda\mu B(v,w)$ vanishes unless $\lambda\mu=1$. So $B$ is nondegenerate on $V$. Its expanding plane and its contracting plane are both isotropic, so its signature is $(2,2)$. Up to a positive factor, such a space is the space of real $2\times2$ matrices $M$ with the form $\det M$. The connected group keeping that form is $\mathrm{SL}_2(\mathbb R)\times\mathrm{SL}_2(\mathbb R)$ acting by $M\mapsto GMH^{-1}$, modulo $(-I,-I)$. The lap lies in it: it lies on the one-parameter group with eigenvalues $z^t,\bar z^t,z^{-t},\bar z^{-t}$, which keeps $B$ because it pairs each eigenvalue with its inverse. The eigenvalues of $M\mapsto GMH^{-1}$ are the quotients $g/h$ of an eigenvalue of $G$ by one of $H$. Matching them to $r^{\pm1}e^{\pm i\theta}$ forces one factor to have eigenvalues $r^{\pm1}$, a boost of rapidity $\ln r$, and the other $e^{\pm i\theta}$, a rotation by $\theta$. The lap therefore boosts from one side and turns from the other. In the limit the boost is by $\sqrt\rho$ and the turn is $139.67^\circ$. A forward rung's single time direction has no such second side: its stretch is a boost in a $(1,1)$ plane.

**What turns, and what stretches?** Choose coordinates on this real four-dimensional block:
$$M=\begin{pmatrix}x_1+t_1&x_2+t_2\\t_2-x_2&x_1-t_1\end{pmatrix},
\qquad \det M=x_1^2+x_2^2-t_1^2-t_2^2.$$
Write $J=\left(\begin{smallmatrix}0&-1\\1&0\end{smallmatrix}\right)$. Right multiplication $M\mapsto MJ$ sends both pairs $(x_1,x_2)$ and $(t_1,t_2)$ through the same quarter turn $(u,v)\mapsto(v,-u)$. Left multiplication $JM$ turns the space pair the same way but the time pair the opposite way. Since $R_\theta=I\cos\theta+J\sin\theta$, this fixes the signs for an arbitrary angle. Here $R_\theta$ denotes the matrix actually multiplying on the right, i.e. $H^{-1}$.

Left multiplication by $G=\operatorname{diag}(s,s^{-1})$, $s>1$, multiplies each $x_i+t_i$ by $s$ and each $x_i-t_i$ by $s^{-1}$. Thus the same boost acts on each pair $(x_i,t_i)$: its diagonal entries are $\cosh(\log s)$ and its off-diagonal entries are $\sinh(\log s)$. In $GM R_\theta$ the first row rotates and scales by $s$; the second rotates and scales by $s^{-1}$. The four eigenvalues are $s e^{\pm i\theta},s^{-1}e^{\pm i\theta}$.

**Why does one time direction give the full stretch?** On lines in $\mathbb R^2$, $G$ acts in a ratio coordinate by $u\mapsto s^2u$. The backward block applies $G$ on one side only; the other side supplies a turn, not another factor of $s$. Compare a [forward boost plane](star.md#the-unity-rung-steps-the-first-salem-rung-trades-with-a-boost-plane) together with one rotation plane. Model this $(3,1)$ block by Hermitian matrices $X$ with form $-\det X$. The action is $X\mapsto AXA^\dagger$, so the two multiplications cannot be chosen independently. In an eigenbasis take $A=\operatorname{diag}(w,w^{-1})$ with $|w|=s$. The diagonal entries scale by $s^2$ and $s^{-2}$; the off-diagonal entry turns by $w/\bar w$ without stretching. The expanding null vector $vv^\dagger$ thus picks up both factors of $s$. For the same limiting Möbius multiplier magnitude $s^2\to\rho$, the forward **spectral radius** tends to $\rho$, the backward one to $\sqrt\rho$. This is not uniform expansion of all vectors. Replay `cargo test --locked --offline --features experimental --example pump_entry backward_spiral` for the signs and an exact non-quarter-turn spectrum.

**Past the split, exactly six rungs keep finite order.** The forest at arm $-1$ has finite order and the pair at arm $-2$ does not. Among the $Q_m$, the cyclotomic products occur exactly at $m=1,2,3,5,8,13$, the Fibonacci numbers through 13. Here are both sides of the rank V at those rungs. A sum denotes a forest with that Coxeter law, not an identification of the paired diagrams.

| Rank | Forward arm | Forward law | Backward arm | Backward law |
|---:|---:|---|---:|---|
| 3 | −1 | $A_1+A_2$ | −3 | $A_1^3$ |
| 4 | 0 | $A_4$ | −4 | $A_2^2$ |
| 5 | 1 | $D_5$ | −5 | $A_1+A_4$ |
| 7 | 3 | $E_7$ | −7 | $A_2+D_5$ |
| 10 | 6 | $E_{10}$ | −10 | $A_4+E_6$ |
| 15 | 11 | $E_{15}$ | −15 | $E_7+A_4+B_4$ |

The sixth backward law is $\Phi_2\Phi_5\Phi_8\Phi_{18}$, with $B_4$ supplying $\Phi_8=x^4+1$. No simply-laced forest has this law: among simply-laced diagrams dividing it, only $D_5=\Phi_2\Phi_8$ carries $\Phi_8$ and only $E_7=\Phi_2\Phi_{18}$ carries $\Phi_{18}$, but there is just one $\Phi_2$. The last finite rung is the first that needs a double link. The next Fibonacci number, 21, stretches.

A law with a repeated root does not say whether its lap returns. The forests at $m=1,2$ do. In the [shift model below](#which-form-does-a-rung-keep-and-where-is-its-time) those two rungs drift instead, and rungs 3, 5, 8 and 13 return either way.

The replay checks every $m\le62$, and a Rouché bound covers every $m\ge23$. Let $z$ be the root of $R$ with positive imaginary part. Since $z^2(z+1)=1$, $F(z)=-1/z$. On the circle $|x-z|=1/25$:

- $|x|>1.11$;
- $|R(x)|=|x-z|\,|x-\bar z|\,|x-1/\rho|>1/10$;
- $|F(x)|\le1/\sqrt\rho+\tfrac1{25}\max_{|y-z|\le1/25}|3y^2-1|<1.08$.

Since $1.11^{23}>10.8$, $|x^mR(x)|>|F(x)|$ on the circle for every $m\ge23$. Then $F+x^mR$ has exactly one root inside the circle, as $x^mR$ does. That root is a root of $Q_m$ of modulus above $1.11$.

[The comb of turn angles](#where-do-the-stretch-and-the-spiral-of-plastic-go-on-a-rung) lowers the threshold to $m\ge15$ and counts the pair: from there on exactly four roots of $(x-1)Q_m$ are off the circle. The Rouché bound adds where the expanding pair sits, within $1/25$ of $z$ and $\bar z$.

Replay `cargo test --locked --offline --features experimental --example pump_entry ladder_run_backward`. It checks the non-monic pair and, for every $m\le62$, the degree, palindrome and value at unity of $Q_m$. It also checks coefficient certificates for the real-root bound: $Q_m(1+y)$ has nonnegative coefficients and $Q_m(-1-y)$ coefficients of one sign. It checks the six finite rungs against the forests' Coxeter laws, with $B_4$'s computed from its Cartan matrix, and searches every product of $A_n$, $D_n$ and $E_6$–$E_8$ laws through rank 15 for the sixth law without finding it. It evaluates the constants of the Rouché bound. For every other rung it certifies exactly one expanding pair. Kronecker's theorem and the real-root bound leave at least four roots off the circle, $z,\bar z,1/z,1/\bar z$. At least $m-2$ lie on it, counted as sign changes of the real function $e^{-id\theta}P(e^{i\theta})$ on $(0,\pi)$, two roots per change. Here $P$ is $Q_m$, or $Q_m/(x+1)$ when the degree is odd, of degree $2d$, and the odd case adds the root $-1$. A sample counts only where $|e^{-id\theta}P(e^{i\theta})|>10^{-9}$, far above the rounding of a sum of at most 33 cosines with small integer weights.

The [classification of backward returns](returns.md) starts from the six cotangent identities and proves that the only extra triples, up to swapping the short arms, are $(2,3,9)$ and $(2,3,14)$. These are E's returns at $m=8$ and $13$.

### How many directions expand at the backward end?

Factor the [short-arm polynomial](star.md#the-law) as $P=CH$, with $C$ a product of reciprocal cyclotomic factors and $H$ the minimal polynomial of the Pisot ceiling $\theta$. Write $d=\deg H$, $H^*(x)=x^dH(1/x)$ and $m=-c-2>0$. Clearing negative powers gives the numerator $C(H-x^mH^*)$; dividing by $x-1$ does not change the off-circle count. **For sufficiently large $m$, exactly $d-1$ roots expand and $d-1$ contract.** The degree is that of the ceiling, not the number of nodes in the short arms.

To rule out extra expanding roots creeping toward the unit circle, consider $x^mH^*-tH$ for $0<t<1$. On $|x|=1$, $|H|=|H^*|>0$. Rouché thus gives the same interior count as for $x^mH^*$, leaving exactly $d-1$ exterior roots. Taking $t$ to one cannot increase that number: a small closed disk about each strictly exterior root keeps its multiplicity under small perturbations. Conversely, take disjoint disks strictly outside the circle about the inverses of the $d-1$ shrinking conjugates of $\theta$. On each boundary $x^mH^*$ eventually dominates $H$. Each disk then contains its one root, and shrinking the disks proves convergence. Reciprocity gives the contracting partners.

A real exterior root needs one expanding direction; a negative one also flips its sign. A nonreal conjugate pair spans a real expanding plane that turns.

**At every long arm at most $d-1$ directions expand, and the time directions left over sit on the circle.** Put $A=\pm x^mH^*$, with the sign that makes it monic, since $H(0)=\pm1$. Then $A^*=\pm H$ and the numerator is $\mp C(A-A^*)$. [The rung form](#which-form-does-a-rung-keep-and-where-is-its-time) needs only a monic $A$. The shift closed by $A-A^*$ keeps the form with generating function $\bigl(A^*(x)A^*(y)-A(x)A(y)\bigr)/(1-xy)$: $m$ squared breaks of $H^*$'s rule plus $H^*$'s own form. By the Schur–Cohn count its negative index is the number of roots of $A$ outside the circle, the inverses of $H$'s $d-1$ conjugates inside, at every $m$. The form is nondegenerate unless two roots of $H$ multiply to 1. Two inner roots cannot, so one would be $\theta$, and $1/\theta$ would be a root of $f=(x-1)^2P=x^{a+b+2}-2x^{a+b+1}+x^a+x^b-1$ with $\theta$. Then $f+f^*=(1+x^2)(x^a+x^b)-2x(x^{a+b}+1)$ vanishes at $\theta$. With $\theta=e^L$ this reads $\cosh L\cosh\frac{(b-a)L}2=\cosh\frac{(a+b)L}2$. The left side is the mean of $\cosh\frac{(b-a+2)L}2$ and $\cosh\frac{(a-b+2)L}2$. Each is at most the right side, and the second is strictly less once $b\ge2$. So the form is nondegenerate for every pair of short arms other than $(1,1)$. Write $e$ for the number of expanding roots, with multiplicity. The form pairs generalized eigenvectors of roots $\lambda,\mu$ only if $\lambda\mu=1$, so the roots on the circle and those off it span orthogonal blocks. Off the circle an expanding and a contracting isotropic space are in duality, of signature $(e,e)$. Hence $e\le d-1$, and the block on the circle carries exactly $d-1-e$ negative squares. E is the case $d=3$: its two time directions [spiral off the circle or turn as one negative clock](#what-does-a-negative-arm-length-give). Above the threshold of [the comb](#where-do-the-stretch-and-the-spiral-of-plastic-go-on-a-rung) the bound is attained. Below it the count can drop, as for $(1,4)$ at $c=-21$, but it never exceeds $d-1$.

| Short arms | Fixed turn removed | $d$ | Limiting expanding space | Roots off circle at $c=-20$ |
|---|---|---:|---|---:|
| $(1,2)$ | none | 3 | one turning plane (plastic) | 4 |
| $(1,3)$ | $x+1$ | 3 | one turning plane (Narayana) | 4 |
| $(1,4)$ | none | 5 | two turning planes | 8 |
| $(2,2)$ | $x^2+x+1$ | 2 | one flipped line (golden) | 2 |

Replay `cargo test --locked --offline --features experimental --lib backward_star_directions`. After removing the fixed turns and endpoint factors, it counts the real traces $x+1/x$ in $(-2,2)$ by Sturm's theorem and checks square-freeness. Each such trace accounts for two unit roots. For short arms $(1,4)$, the off-circle count drops from eight at $c=-20$ to four at $c=-21$. Half of each count is expanding: four roots, then two. The finite replay alone says nothing about later arms. Rouché's argument above proves that eventually exactly $d-1=4$ roots expand, so the dip is not monotone decay. The form bound caps the expanding count at $d-1$ for every arm. Nor do all Hoffman ceilings $\beta_b$ need $b$ directions: already at $b=3$ the extra degree is a half turn, not an expanding direction.

Replay `cargo test --locked --offline --features experimental --lib backward_stars_never_expand`. It covers the 24 pairs of short arms with $a+b\le10$ other than $(1,1)$. For each, it checks that $H$ has one root outside the circle and that the form of $x^mH^*$ has negative index exactly $d-1$ for $m\le40$. For $m\le14$, where the exact Sturm chains of the traces fit in 128-bit integers, it counts expanding roots with multiplicity along the chain of gcds with the derivative. All 336 counts are at most $d-1$, and 226 fall below it. Replay `cargo test --locked --offline --features experimental --lib no_pair_of_short_arms` finds $H$ equal to neither its reversal nor its negative for every pair with $a+b\le30$.

### Where do the stretch and the spiral of plastic go on a rung?

**Into the spacing of its turn angles.** From $n=10$ up, the forward rung stretches along one real line; its expanding root does not spiral. Yet its law is built from plastic's cubic, whose other two roots spiral. At the backward end, a nonreturning $Q_m$ expands along a spiralling pair instead. The same cubic controls the angles in both cases. On the unit circle $R(x)=-x^3\overline{F(x)}$, so $x^{n-2}F+R$ vanishes at $x=e^{i\theta}$ exactly when $x^{n-5}F(x)^2$ is a positive real number. Let $\Theta_n(\theta)$ be the argument of that product, followed continuously from $\Theta_n(0)=0$. Call $\Theta_n/2\pi$ the **level**. The roots of $(x-1)E_n$ on the circle are the angles at a whole level.

For one root $r$ of $F$, $\frac{d}{d\theta}\arg(e^{i\theta}-r)=\tfrac12\bigl(1+P_r(\theta)\bigr)$ with

$$P_r(\theta)=\frac{1-|r|^2}{|e^{i\theta}-r|^2}.$$

For $|r|<1$ this is the Poisson kernel: $P_r\,d\theta/2\pi$ is the [harmonic measure of the circle seen from $r$](../../research/phase/salem/exchange.md#two-spirals-with-separate-centres), of total one. For the root $\rho$ outside the circle, $P_\rho=-P_{1/\rho}$. Plastic's other roots $w,\bar w$ have modulus $\rho^{-1/2}$ and arguments $\pm139.67^\circ$. So

$$\Theta_n'(\theta)=(n-2)+P_w(\theta)+P_{\bar w}(\theta)-P_{1/\rho}(\theta),\qquad\Theta_n(\theta)=(n-2)\theta+H(\theta),$$

where $H(\theta)/2\pi$ is the harmonic measure of the arc from $0$ to $\theta$ seen from $w$, plus that seen from $\bar w$, minus that seen from $1/\rho$. The backward law $(x-1)Q_m=F+x^mR$ gives the mirror image, $m\theta-H(\theta)$.

**What the comb says.** Where the level rises there is one turn angle at each whole level. With $H$ left out the angles would be evenly spaced, $n-2$ to the turn. Each spiralling root adds one angle, crowded about its own direction $\pm139.67^\circ$ as harmonic measure seen from modulus $\rho^{-1/2}$ is crowded. The stretch takes one away, thinned out about angle zero. So a forward rung does carry plastic's spiral, as a crowding of its clocks at the spiral's angle. A backward rung carries the stretch as one extra clock about zero.

**The slowest angle is zero, at every forward rank.** Put $t=2\cos\theta$. The [end of the delay line](#which-form-does-a-rung-keep-and-where-is-its-time) gives $H'=N/D$, with $N=2-(1+t)^2$ and $D=|F(e^{i\theta})|^2=5+4t-t^2-t^3>0$. Factor $7D+N$:

$$\Theta_n'(\theta)=n-9+\frac{(2-t)((7t+11)^2+5)}{7D}.$$

Thus the minimum is exactly **minus the Cartan determinant**, attained only at zero modulo a turn. There $D=1$ and $2-t=\theta^2+O(\theta^4)$. At rank nine the rate starts as $90\theta^2$, so $\Theta_9=30\theta^3+O(\theta^5)$. The same 30 sets [how fast the reciprocal trace crosses 2](growth.md#how-fast-does-the-reciprocal-trace-cross-2).

| Rung | Level at angle zero | Level zero is met | Roots of $E_n$ off the circle |
|---|---|---|---|
| $n\le8$ | starts downhill | again at $2\pi/h$, the first turn angle | none |
| $n=9$ | flat, leaving as $\theta^3$ | at zero only, three times over | none; the root 1 is double |
| $n\ge10$ | rises, as everywhere | at zero only, once | the Salem pair $\lambda^{\pm1}$ |

Here $h=3,5,8,12,18,30$ for $n=3,\dots,8$ is the Coxeter number, that of $A_2$ at the forest $n=3$. At nine, $x^7F+R=(x^2-1)(x^3-1)(x^5-1)$: all roots lie on the circle, and precisely three factors vanish simply at 1. From ten up the level gains $n-1$ in a full turn, so $(x-1)E_n$ has $n-1$ roots on the circle and $E_n$ has exactly two off it. The root that level zero carried has not gone. Off the circle the condition is that $x^{n-2}F/(-R)$ equals one; on the positive real axis that quotient is real, and it equals one at $\lambda$. In this sense the first turn angle of a finite rung and the stretch of an infinite one are one root followed through nine: on the circle below it, at 1 on it, on the real axis above.

**Backward, the last reversal is at delay fourteen.** The rate is $m-H'$. With $u=2t+3$,

$$8(15D-N)=1+11u+(107-15u)u^2>0.$$

For $0\le u\le7$ every term is nonnegative and the first is positive. For $u<0$ even $1+11u+107u^2$ is positive. So from fifteen on the level rises everywhere. It gains $m-1$ in a full turn: $F+x^mR$ has $m-1$ roots on the circle and four off it, one expanding pair and its reciprocals.

At $t=-38/25$ the bend exceeds 14, while at $t=-2,2$ it is $1,-7$. Thus for **each** $2\le m\le14$ the cubic $mD-N$ changes sign twice between the endpoints. There is no room for another root there: a third crossing would leave opposite endpoint signs, a touch would take two more degrees. This locates a single reversed stretch on the upper half circle. At $m=1$ use $D-N=(t+2)(2+2t-t^2)$ instead. Reversal alone does not give a return: fourteen reverses and misses.

For [other short arms](#how-many-directions-expand-at-the-backward-end) a coarser bound suffices. With $d=\deg H$, the level of $H-x^mH^*$ has rate $m+P_s-\sum_rP_r$, where $s$ is the inverse of the ceiling and $r$ runs over its conjugates inside the circle. Once $m$ exceeds $\sum_r(1+|r|)/(1-|r|)$, the sum of their kernel peaks, the level rises everywhere and gains $m-d+2$ in a full turn, so exactly $d-1$ roots expand. The sum is $28.50$ for plastic, $20.99$ for Narayana's number and $4.24$ for golden.

**Why the returns stop at thirteen.** For $2\le m\le14$ the level reverses on one stretch of the upper half circle, about the spiral's angle. It falls from a top to a bottom less than one level lower. A whole level between them is crossed three times in place of once. Those two extra angles, with their mirror images, are the four roots that are otherwise off the circle. So **such a rung returns exactly when a whole level lies between the bottom and the top of its reversed stretch.**

| $m$ | Bottom | Top | Whole level held |
|---:|---:|---:|---|
| 2 | 0.4615 | 1.0000 | 1, touched at the top |
| 3 | 0.9000 | 1.3397 | 1 |
| 4 | 1.3281 | 1.6885 | none |
| 5 | 1.7495 | 2.0436 | 2 |
| 6 | 2.1661 | 2.4034 | none |
| 7 | 2.5787 | 2.7670 | none |
| 8 | 2.9881 | 3.1338 | 3 |
| 9 | 3.3946 | 3.5034 | none |
| 10 | 3.7986 | 3.8755 | none |
| 11 | 4.2000 | 4.2501 | none |
| 12 | 4.5990 | 4.6272 | none |
| 13 | 4.9954 | 5.0068 | 5 |
| 14 | 5.3886 | 5.3896 | none |

At $m=2$ the top touches level 1 at $120^\circ$: a double root, the law $\Phi_3^2$. At $m=1$ the reversal runs on to the half turn, where the law $(x+1)^3$ has its only roots. At $m=13$ level 5 is crossed at $135^\circ$, $140^\circ$ and $144^\circ$, an eighth-root, an eighteenth-root and a fifth-root angle: this is how $\Phi_8$, $\Phi_{18}$ and $\Phi_5$ come to share one law. At $m=8$ level 3 is crossed at $120^\circ$, $144^\circ$ and $150^\circ$.

The reversed stretch sits about level $m\tau-0.043$, where $\tau=0.38798$ is plastic's turn $139.67^\circ$ as a fraction of a circle. Its height shrinks from $0.54$ at $m=2$ to $0.001$ at $m=14$. The levels held, over the rung, are $1/2$, $1/3$, $2/5$, $3/8$ and $5/13$. Each is the Farey neighbour of the next, and they are ratios of Fibonacci numbers two apart: the approximations of the golden angle, $0.38197$ of a circle. Plastic's turn lies close enough to the golden angle to be caught at the same rungs while the stretch is still tall. That is the sense in which the returns are Fibonacci, and why the pattern ends: the stretch has closed before 21, and the next approximation of $\tau$ itself is $7/18$, not $8/21$.

**Can I keep my clock after adding a site?** At rank 13 the sixth turn angle is $\pi$. Add one site. If you allow a quarter turn of lead, keep the old clock for six laps. Seven is too many. You can decide without finding the new frequency.

Track the same positive whole level $k$ on the upper half circle, starting at rank $n\ge9$. Keep its old angle $a$ in radians per lap. At rank $r>n$ the phase at $a$ has gained exactly $(r-n)a$. The new angle $b$ is smaller. Since $r-9\le\Theta'_r<r+13$, the lead in $h$ laps is bounded by

$$\frac{h(r-n)a}{r+13}<h(a-b)\le\frac{h(r-n)a}{r-9}.$$

At 13→14 these bounds alone clear two laps and rule out fourteen. In between, try the **last angle you can afford**. With $B$ radians left, keep the clock iff $\Theta_r(a-B/h)\le2\pi k$; a nonpositive trial angle passes outright. One phase evaluation, no root search. If the reading straddles the threshold, narrow the error or shorten the run. If you already have $b$, just subtract.

Start the hands together. Carry the lead, not its remainder after a turn or just the verdict. Six laps at 14 and two at 15 each fit separately but miss together. A bound on the lead buys a conservative remaining budget. This compares frequencies, not motion after transplanting a state. Exclude level zero: at nine the slope vanishes there, and above nine the root of $E_n$ has left the circle.

**What still needs measuring?** The two sign changes bracket the ends of the reversal exactly. Their levels in the table are numerical, as is the maximum bend $14.2566$ near $139.68^\circ$. To find it, differentiate $N/D$ in $t$: the numerator is $-(t^4+4t^3+3t^2+8t+14)$. The polynomial in parentheses changes sign once: its derivative $4t^2(t+3)+6t+8$ is positive on $[-2,2]$. The [classification of backward returns](returns.md#which-returns-fill-the-degree) proves completeness of the six returns independently; see the [exact replay](#what-does-a-negative-arm-length-give).

**Prior art.** $x^{n-2}F+R$ is [Salem's construction](https://arxiv.org/html/1408.0195v3#S3.SS1) on the Pisot polynomial $F$, and that all but two of its roots lie on the circle is classical. The quotient $x^kF/F^*$ is a ratio of finite Blaschke products, and the argument of a Blaschke product on the circle has the sum of its zeros' Poisson kernels as derivative ([Garcia, Mashreghi and Ross, *Finite Blaschke Products and Their Connections*, 2018](https://doi.org/10.1007/978-3-319-78247-8)). Added here: the reading of the bent comb as harmonic measure seen from plastic's roots, the rate $n-9$ that ties the reversal to the determinant, the explicit thresholds at the backward end, and the reversed-stretch test for a return. No claim of priority for the root counts.

Replay `cargo test --locked --offline --features experimental --test turn_comb`. It checks both factorizations against the cubic, the rate at zero against the determinant for ranks 3 to 30, the first turn angle against $2\pi/h$ below nine and the cubic start at nine. For rungs 10 to 30 it matches the level against exact adjacency counts at sixteen rational thresholds. Backward, it rebuilds the table by bisection, checks the shared levels at 8 and 13 and counts the circle roots by sign changes for $15\le m\le40$. It also checks twenty rungs past each summed-peak threshold.

### Which form does a rung keep, and where is its time?

**A sum of squares of plastic's own rule, with one time direction forward and two backward.** [The comb](#where-do-the-stretch-and-the-spiral-of-plastic-go-on-a-rung) locates them: its rate at an angle is the squared length of the lap's eigenvector there, so a stretch of the comb that falls is an arc of negative squares.

Take lists $a=(a_0,\dots,a_{N-1})$ of numbers, with $N=n+1$ on forward rung $n\ge3$ and $N=m+3$ on backward rung $m\ge1$, and put

$$K_n(a)=\sum_{t=0}^{n-3}\bigl(a_t-a_{t+2}-a_{t+3}\bigr)^2+a_{n-2}^2+a_n^2-\bigl(a_{n-2}+a_{n-1}+a_n\bigr)^2,$$

$$\tilde K_m(a)=\sum_{t=0}^{m-1}\bigl(a_{t+3}-a_{t+1}-a_t\bigr)^2-a_m^2-a_{m+2}^2+\bigl(a_m+a_{m+1}+a_{m+2}\bigr)^2.$$

Each term of a sum is the amount by which four neighbours break plastic's rule, read downward as $a_t=a_{t+2}+a_{t+3}$ or upward as $a_{t+3}=a_{t+1}+a_t$. The last three entries carry an end term, and the backward end term is the forward one with its sign reversed. The $N$ quantities that are squared are whole-number coordinates with a whole-number inverse: the breaks are triangular in the $a_t$, and the outer two of three entries together with the sum of the three recover all three. So the signature can be read off, and the matrix of either form has determinant $\pm1$. **$K_n$ is $n$ squares less one; $\tilde K_m$ is $m+1$ squares less two.** A negative square is a time direction in the [sense above](#what-does-a-negative-arm-length-give).

The end term, $\alpha^2+\gamma^2-(\alpha+\beta+\gamma)^2$ on three entries $\alpha,\beta,\gamma$, is plastic's own three-dimensional form. It has one square for each root of $F$, positive for the two spiralling roots inside the circle and negative for the stretch outside it: the [Schur–Cohn count](../identities/trees.md#what-acts-on-an-integer-lattice). Running backward inverts all three roots, so the spiralling pair becomes two time directions and the stretch becomes a space direction.

**The lap.** Let $\sum_ip_ix^i$ be the rung's law times $x-1$: $x^{n-2}F+R$ forward and $F+x^mR$ backward, monic of degree $N$. The lap $D$ moves every entry of a list down one place and lets the law fill the last: $(Da)_i=a_{i+1}$ for $i<N-1$, and $(Da)_{N-1}=-\sum_{i<N}p_ia_i$. The list $a_i=\lambda^i$ is an eigenvector exactly when $\lambda$ is a root, so $D$ has that law, with a single Jordan block for each root.

**$D$ keeps the form.** Put $A=x^{n-2}F$ forward and $A=x^mF^*$ backward, where the star reverses the coefficients, so $F^*=-R$ and the law is $\pm(A-A^*)$. Write $K(a,b)=\sum_{i,j}K_{ij}a_ib_j$ for the bilinear form. Then

$$\sum_{i,j}K_{ij}\,x^iy^j=\frac{A^*(x)A^*(y)-A(x)A(y)}{1-xy}.$$

Forward, with $k=n-2$, the numerator is $F^*(x)F^*(y)(1-x^ky^k)+x^ky^k\bigl(F^*(x)F^*(y)-F(x)F(y)\bigr)$. Over $1-xy$ the first part is $\sum_{t<k}x^tF^*(x)\,y^tF^*(y)$, the squared breaks, and the second is $x^ky^k\bigl(1+x^2y^2-(1+x+x^2)(1+y+y^2)\bigr)$, the end term. Backward $F$ and $F^*$ change places. Now reduce polynomials by the law in each variable. Then $A=A^*$, the numerator vanishes, and $xy\cdot K=K$. A list assigns the number $a_i$ to the power $x^i$ and $D$ reads it one power on, so this says $K(Da,Db)=K(a,b)$.

**The comb's rate is an eigenvector's square.** For $x=e^{i\theta}$ let $v_\theta$ be the list $a_i=x^i$. On the circle $b=A/A^*$ has modulus one, and its argument is the level's angle: $\Theta_n$ forward, $m\theta-H$ backward. The fraction above is $A^*(x)A^*(y)\bigl(1-b(x)b(y)\bigr)/(1-xy)$. As $y\to\bar x$ the quotient tends to $x\,b'(x)/b(x)$, the rate at which that argument turns. Since $|A^*|=|F|$ on the circle,

$$K(v_\theta,\bar v_\theta)=|F(e^{i\theta})|^2\times\bigl(\text{the comb's rate at }\theta\bigr).$$

Read the left side off the squares: each break has modulus $|F|$, and the end term is $2-|1+x+x^2|^2$. With $c=\cos\theta$ that gives the bend in closed form,

$$H'(\theta)=P_w+P_{\bar w}-P_{1/\rho}=\frac{1-4c-4c^2}{5+8c-4c^2-8c^3},$$

whose denominator is $|F(e^{i\theta})|^2>0$. On the upper half circle the bend $H'$ changes from negative to positive at $c=(\sqrt2-1)/2$, or $\theta\approx78.05^\circ$: turn angles are thinned on the stretch's side of that angle and crowded on the spiral's. At $c=-3/4$, the turn of the [non-monic pair at arm $-2$](#what-does-a-negative-arm-length-give), the bend equals 14 exactly, so the comb of backward rung 14 turns round precisely there.

- **A clock.** At a simple nonreal root $e^{i\theta}$ on the circle, the real and imaginary parts of $v_\theta$ span a plane that $D$ turns. Since $e^{2i\theta}\ne1$, the fraction gives $K(v_\theta,v_\theta)=0$. In that real basis the form is the ordinary squared length times $\tfrac12|F|^2$ times the rate. A clock where the comb rises is two space directions. A clock where it falls is two time directions. At $+1$ or $-1$ the eigenvector is already real; its square is the full $|F|^2$ times the rate.
- **A stretch or a spiral.** For roots $\lambda,\mu$ of the law the fraction gives $K(v_\lambda,v_\mu)=0$ unless $\lambda\mu=1$. An eigenvector off the circle is null, and pairs only with the eigenvector of the inverse root.
- **The fixed list.** The list of ones is fixed. Its square is the rate at angle zero: $(n-2)+2-3^2=n-9$ forward and $m-2+3^2=m+7$ backward. The nine of the ladder is the square of three ones.

**Where the time sits.**

| Rung | Negative squares | Where they sit | What the lap does |
|---|---|---|---|
| forward $n\le8$ | one | the fixed list, of square $n-9$ | turns about it, with order $6,5,8,12,18,30$ |
| $n=9$ | one | on no eigenvector: the fixed list is null | drifts; one Jordan block of three at the root 1 |
| $n\ge10$ | one | the plane of $\lambda$ and $1/\lambda$ | travels $\ln\lambda$ a lap along one line |
| backward $m=3,5,8,13$ | two | one clock, at $144^\circ,135^\circ,144^\circ,140^\circ$ | turns, with order $10,24,60,360$ |
| $m=1,2$ | two | on no eigenvector: null ones at $180^\circ$ and $120^\circ$ | drifts; Jordan blocks of three and of two |
| every other $m$ | two | the spiral's four-dimensional block | travels and turns |

Forward, the one time direction moves as $n$ passes nine. Below nine the fixed list is time-like, and everything orthogonal to it, the rung itself, is Euclidean. Above nine the fixed list is space-like and the rung holds the time direction in its stretch. At $n=3$ the order is 6, for the forest $A_1+A_2$, though its first turn angle is a third of a turn.

Backward the fixed list is always space-like, since $m+7>0$, and both time directions stay on the rung. Where every root is simple and on the circle, the form splits over the clocks and the roots $\pm1$. Those two roots have squares $m+7$ and $m-1$, so the two negative squares must be one clock. It is the middle one of the three angles at which the [held level](#where-do-the-stretch-and-the-spiral-of-plastic-go-on-a-rung) is crossed, the one crossing where the comb falls. Where four roots are off the circle, their block has signature $(2,2)$ and holds both. What is left is then positive definite, so every other root is simple and every clock is space-like.

**A return and a spiral are two states of the same two time directions**: a falling clock beside a rising one on the circle, or the two merged and gone from it as a spiral. Rung 2 is the merging itself. Its comb touches level 1 at $120^\circ$ without crossing, the rate there is zero, and the eigenvector is null.

**Rungs 1 and 2 drift here.** A shift closed by its law has one Jordan block for each root, so a repeated root is never a plain turn. At rung 2, with law $(x-1)\Phi_3^2$, $(D^3-1)^2=0$ but $D^3\ne1$. At rung 1, with law $(x-1)(x+1)^3$, $(D^2-1)^3=0$ and no lower power vanishes. They are to the backward end what nine is forward, where $(D^{30}-1)^3=0$. The forests $A_1^3$ and $A_2^2$ of the [table above](#what-does-a-negative-arm-length-give) have the same laws and finite order: a law with a repeated root does not decide between a turn and a drift. For laps of every three-arm star, [the period and depth table](returns.md#which-returns-turn-and-how-fast-do-the-others-drift) says which returns turn and how fast the others drift.

**One sequence, read both ways.** Because $D$ keeps $K$, the inverse matrix is unchanged when both its indices move one place: its entries depend only on $|i-j|$. They are terms of

$$\dots,\,-4,\,3,\,-1,\,-1,\,2,\,-2,\,1,\,0,\,-1,\;\mathbf 1,\;-1,\,0,\,0,\,-1,\,0,\,-1,\,-1,\,-1,\,-2,\,-2,\,-3,\,-4,\,-5,\dots$$

the sequence $s_k=s_{k-2}+s_{k-3}$ through $s_0,s_1,s_2=1,-1,0$, run both ways from the bold $s_0$. Forward rung $n$ has $(K_n^{-1})_{ij}=s_{|i-j|}$, and backward rung $m$ has $(\tilde K_m^{-1})_{ij}=-s_{-|i-j|}$. Upward the sequence becomes minus the Padovan numbers and grows by $\rho$ a step. Downward it keeps changing sign, growing by $\sqrt\rho$ and turning by $139.67^\circ$ a step. So the stretch and the spiral of plastic are the two directions of one sequence. A rung is a window of it that starts at $s_0$: forward rungs look up it, backward rungs look down.

*Proof of the row, forward.* Pair a polynomial in $y$ with the sequence by $y^j\mapsto s_j$. By the recurrence the pairing kills every multiple of $F$, and it sends $F^*$ to $s_0-s_2-s_3=1$. Let $M_r(x)$ be the pairing of $y^rK(x,y)$. Applied to $(1-xy)K=F^*(x)F^*(y)-x^ky^kF(x)F(y)$ it gives $M_r-xM_{r+1}=c_rF^*(x)$ with $c_r=s_r-s_{r+2}-s_{r+3}$. Since $\sum_{k\ge0}s_kx^k=(1-x-x^2)/F^*(x)$, one finds $\sum_rc_rx^r=1/F^*(x)$. Summing over $r$ gives $M_0=1$: the first row of the inverse is $s_0,\dots,s_{N-1}$. Backward the same argument runs with $F$ and $F^*$ exchanged.

The upward terms are the coefficients of $g(x)=(1-x-x^2)/(1-x^2-x^3)$ about zero, and the same fraction expanded about infinity has $-s_{-k}$ as the coefficient of $x^{-k}$ for $k\ge1$. Also $g(x)+g(1/x)-1=1/\bigl(F(x)F(1/x)\bigr)$, which on the circle is $1/|F|^2$. Both families of forms come from that one weight, expanded from the two sides of the circle. The poles of $g$ on the wrong side for the expansion are $1/\rho$ forward and the pair $1/w,1/\bar w$ backward, and their number is the number of time directions.

**Forward, this is a known lattice.** Take $\mathbb Z^{n+1}$ with the product $-\ell\ell'+\sum_ie_ie_i'$: the classes of a plane blown up at $n$ points, with the sign of the intersection product reversed. Let $w$ be the Coxeter lap, the mirror in $\ell-e_1-e_2-e_3$ followed by those in $e_i-e_{i+1}$. Its law is $(x-1)E_n$, it fixes the canonical vector $(-3;1,\dots,1)$ of square $n-9$, and the rung $E_n$ is the part orthogonal to that vector ([McMullen, 2007, §§2–3](https://doi.org/10.1007/s10240-007-0004-x)). For every $n\ge3$ the laps $w^ie_1$ of the first exceptional class, $0\le i\le n$, have products $s_{|i-j|}$: this is [proved below](#what-does-a-lap-do-to-those-squares), and the replay checks $3\le n\le40$. That matrix has determinant $\pm1$, so they are a basis of the whole lattice. Recording a vector $v$ by the list $a_i=v\cdot w^ie_1$ then turns the product into $K_n$, the lap $w^{-1}$ into the shift $D$, and the canonical vector into the list of ones. So the factor $x-1$ in $(x-1)E_n$ is the canonical vector, the comb's rate $n-9$ at angle zero is its square, and $K_n$ writes this lattice in the coordinates where the lap is a shift. The backward forms have no such model here: they are the same sequence read downward.

**Is the whole-number inverse special to plastic?** Among the three [ceilings run through the comb](#where-do-the-stretch-and-the-spiral-of-plastic-go-on-a-rung), yes. The squares do not need plastic. For any monic whole-number $H$ and $A=x^kH$ the reversal is $A^*=H^*$, so the same fraction is $k$ squared breaks of $H$'s rule plus $H$'s own form on the last $\deg H$ entries. The breaks lead with a one, so the determinant is that of $H$'s own form at every length. The replay computes it: $-1$ for plastic, $-3$ for Narayana's number, $x^3-x^2-1$, and $-4$ for golden, $x^2-x-1$. For these three it equals $\prod_{i,j}(1-\alpha_i\alpha_j)$ over the roots of $H$, with $i=j$ included. The pairs $i=j$ give $(-1)^{\deg H}H(1)H(-1)$, which is $-3$ for Narayana's number, and golden's two roots have product $-1$, which gives the factor $2^2$. So a line closed on Narayana's or golden's ceiling keeps a whole-number form whose inverse is not whole. The determinant $\pm1$, the sequence $s_k$ and the blown-up plane are plastic's alone among the three.

**What one time direction does.** With one negative square, the lists of square $-1$ form two bowls, and either bowl is hyperbolic space. It looks the same at every point and in every direction, as a sphere does, but it widens instead of closing up: a circle of radius $r$ has circumference $2\pi\sinh r$, about $\pi e^r$. The first three rows give its [rotation, shear and boost](growth.md#what-do-the-first-shear-and-boost-move). Below nine, the time-like fixed list can be scaled to a point of the bowl, and the lap turns about that point. At nine its null ray is a point of the horizon; the lap fixes that point but none inside. Above nine the two null eigenrays of $\lambda$ and $1/\lambda$ mark the ends of a straight line, the axis. Points **on the axis** advance by $\ln\lambda$ per lap. Points off it stay the same distance from it, and the clocks can turn their directions about it. The axial distance is the logarithm of stretch: travelling $d$ along the axis multiplies the null vector ahead by $e^d$ and the one behind by $e^{-d}$.

**What two do.** With two negative squares the lists of square $-1$ form one connected piece, not two bowls. The lap can turn its two time directions into each other as a clock, and then every list stays bounded: the four simple-root returns. Or it can spiral. The two factors acting on the spiral's [four-dimensional block](#what-does-a-negative-arm-length-give) each act on a hyperbolic plane: one travels along its axis by $2\ln|z|$ per lap, the other turns about a point. These planes describe the two actions; they are not the set of lists of square $-1$. For a list with a nonzero expanding component, that component eventually dominates. Forward this picks out one null line. Backward it picks out the real null plane spanned by the real and imaginary parts of the expanding eigenvector, but no limiting line: each lap turns the component through the same nonzero angle modulo $\pi$. A list with no expanding component, such as the fixed list, does neither. In the limit the axial travel is $\ln\rho$, the same as forward. Only half of it shows as logarithmic stretch, $\ln\sqrt\rho$, because one factor boosts and the other turns.

**Where is the bowl with two time directions?** A point of the bowl is a time-like line. With two time directions the matching space is the set of time-like planes, the planes on which the form is negative definite. It is one connected space of $2(m+1)$ real dimensions. The isometries carry any of its points to any other, and those that keep one point form a compact group. It is a Hermitian symmetric space, as the hyperbolic plane is in the one-time case ([Bruinier, 2006, §2.4](https://arxiv.org/abs/math/0609763), with the sign of the form reversed).

So a lap keeps a time-like plane only if its powers stay bounded, and the three cases below, at and above nine come back. A return at $m=3,5,8,13$ keeps exactly one time-like plane, that of its negative clock. Its roots are simple, so a plane it keeps is a clock's plane or contains the fixed list, whose square $m+7$ is positive; and the one negative clock, whose sign is measured, uses both negative squares. Rungs 1 and 2 drift and a spiral stretches, so they keep none.

At the edge of Bruinier's projective model, a null line labels a boundary point and a totally null plane labels a boundary component of complex dimension one (Lemma 2.20). A spiral preserves two such components: one for the real plane of its expanding pair and one for the contracting pair.

**Proved, checked and measured.** Proved for every rung: that $D$ keeps the form; the squares, hence the signature and the determinant $\pm1$; the rate identity and the closed form of the bend; the square of the fixed list; the inverse as the two-sided sequence; that an eigenvector off the circle is null and a clock has the sign of the comb's rate. The placement on stretching rungs then follows from the count of four roots off the circle, which is the [comb's](#where-do-the-stretch-and-the-spiral-of-plastic-go-on-a-rung) from $m=15$ and the [replay's](#what-does-a-negative-arm-length-give) through 62. The identification with the blown-up plane's lattice is [proved below](#what-does-a-lap-do-to-those-squares) for every $n\ge3$. Checked in exact integers, rung by rung: the orders and Jordan blocks of the table. Measured in floating point: the sign of the square at each turn angle of rungs 3, 5, 8 and 13, of size at least $0.14$.

**Prior art.** The fraction defining $K$ is the Schur–Cohn form of $A$, whose negative squares count the roots of $A$ outside the circle. It is a Bezout-type matrix, and that the inverse of a Toeplitz matrix is one is well known ([Rost, 2008](https://files.ele-math.com/articles/oam-02-23.pdf)). The sign of a form at an eigenvalue on the circle, and the rule that such eigenvalues leave the circle only where opposite signs meet, are Krein's ([Gohberg, Lancaster and Rodman, *Indefinite Linear Algebra and Applications*, 2005](https://doi.org/10.1007/b137517)). Lattices of determinant $\pm1$ with an isometry of a prescribed law are studied, for even lattices, by [Gross and McMullen](https://people.math.harvard.edu/~ctm/papers/home/text/papers/unim/unim.pdf). The forward lattice, its Coxeter lap and the law $(x-1)E_n$ are McMullen's, cited above. Added here: the form written as squared breaks of plastic's rule; the comb's rate as the eigenvector's square, with the bend in closed form; the backward forms as the same sequence read downward; and the placement of the time directions rung by rung. No claim of priority for the form or the lattice.

Replay `cargo test --locked --offline --features experimental --test turn_comb`. For forward rungs 3 to 40 and backward rungs 1 to 40 it checks in exact integers that the shift keeps the form, that the stated coordinates diagonalise it with one or two negative squares, that the fixed list has square $n-9$ or $m+7$, and that the form times the two-sided sequence is the identity. It rebuilds the blown-up plane's lattice for $3\le n\le40$ and matches the laps of $e_1$, the law and the canonical vector. It checks the rate identity and the closed form of the bend at 39 angles, the exact values at $\cos\theta=-3/4$ and $-19/25$, the orders and Jordan blocks of the table, and the sign of the square at every turn angle of rungs 3, 5, 8 and 13.

### What does a lap do to those squares?

**It moves the breaks one place along a delay line and passes the one that falls off through a fixed junction. The rung number is only the line's length, and running backward turns the junction's port round.**

Name the squared quantities of [the form](#which-form-does-a-rung-keep-and-where-is-its-time): the breaks $b_0,b_1,\dots$, of which there are $n-2$ forward and $m$ backward, then three words $u,v,\sigma$ for the outer two of the last three entries and the sum of all three. The form is $\sum b_t^2+E$ forward and $\sum b_t^2-E$ backward, with $E=u^2+v^2-\sigma^2$. A lap moves $b_{t+1}$ to $b_t$. The break $b=b_0$ leaves the line, and a new one, $b^+$, enters at the far end:

| | Forward | Backward |
|---|---|---|
| $b^+$ | $-b+u-\sigma$ | $-b+u-\sigma$ |
| $u^+$ | $-u-v+\sigma$ | $-u-v+\sigma$ |
| $v^+$ | $b-v+\sigma$ | $-b+u-v$ |
| $\sigma^+$ | $b-u-v+2\sigma$ | $-b-v+\sigma$ |

The law fills the new last entry of the list, which is $v^+$, and the rest is substitution. Nothing in the table mentions $n$ or $m$. **Every forward rung is one four-entry junction closed on a line of $n-2$ words, and every backward rung is one other junction closed on a line of $m$.** Closed on a single word, the junction is the whole lap: forward rung 3, a turn of order six, and backward rung 1, the [drift](#which-form-does-a-rung-keep-and-where-is-its-time).

**Backward is the same junction with its port reversed.** Solve the first forward line for the break that came in: $b=-b^++u-\sigma$. Put that into the other three forward lines and the backward column appears, with $b$ and $b^+$ exchanged. What left on the line now arrives from it, and nothing else changes.

The ledger shows what that does. Forward, the junction keeps $b^2+E=(b^+)^2+E^+$: what the port brings in is added to the junction's store $E$. Exchange $b$ and $b^+$ and the same line reads $b^2-E=(b^+)^2-E^+$: the store now counts against the line. $E$ is plastic's own form, two squares less one. Counted against the line it is one square less two. **That is the whole reason a backward rung has two time directions.**

**The loop.** Take a mode, in which a lap multiplies every word by $x$. The last three lines of the table then fix $u,v,\sigma$ as multiples of $b$, and the first gives $b^+=S(x)\,b$ with $S=F^*/F$ forward and $S=F/F^*$ backward. Along the line each word is $x$ times the one before it, so the break entering is $x^{n-2}$ or $x^m$ times the break leaving. The law is those two agreeing: $x^{n-2}=F^*(x)/F(x)$, or $x^m=F(x)/F^*(x)$. On the circle $|S|=1$, and the law says the line's phase and the junction's agree up to whole turns, which is a whole [level](#where-do-the-stretch-and-the-spiral-of-plastic-go-on-a-rung). The comb's rate is how fast that difference of phases turns with the angle: $n-2$ from the line plus $H'$ from the junction forward, $m$ from the line less $H'$ backward. The [rate identity](#which-form-does-a-rung-keep-and-where-is-its-time) is the same loop's ledger. On the list $a_i=e^{i\theta i}$ each break has squared modulus $|F|^2$, and the junction's store is $E=1-4c-4c^2=|F|^2H'$, added forward and counted against the line backward.

If a junction kept the plain sum of squares, as the [scattering map of the harmonic read](../../proofs/harmonics.md) does, the whole loop would keep one too, and no list could grow. This junction keeps a difference of squares, so its store has either sign. On the upper half circle it is negative on the stretch's side of $78.05^\circ$ and positive on the spiral's. Forward, the loop's total at angle zero is $n-9$: negative below nine, where the fixed list is the one time direction, and positive above. Backward the total is negative on the reversed stretch, which exists for $m\le14$.

**Forward, the junction is the Cremona mirror.** In the [blown-up plane's lattice](#which-form-does-a-rung-keep-and-where-is-its-time) the mirror in $\ell-e_1-e_2-e_3$ is the Cremona involution ([McMullen, 2007, §3](https://doi.org/10.1007/s10240-007-0004-x)), and the mirrors in $e_i-e_{i+1}$ multiply to the cycle $e_i\mapsto e_{i-1}$, $e_1\mapsto e_n$. The Coxeter lap $w$ is the involution followed by the cycle. So $w$ sends $e_i$ to $e_{i-1}$ for $i\ge4$, and

$$e_3\mapsto\ell-e_n-e_1,\qquad e_1\mapsto\ell-e_1-e_2,\qquad e_2\mapsto\ell-e_n-e_2,\qquad\ell\mapsto2\ell-e_n-e_1-e_2.$$

Record a vector $x$ by its products with the classes: $\sigma=x\cdot\ell$, $u=x\cdot e_1$, $v=x\cdot e_2$, and the line $b_t=-x\cdot e_{n-t}$ for $0\le t\le n-3$. Its square is $\sum b_t^2+u^2+v^2-\sigma^2$. Since $(w^{-1}x)\cdot e=x\cdot we$, the four images are the forward column of the table and the cycle is the line, both read for $w^{-1}x$. Nothing here depends on $n$. **So for every $n\ge3$ the squared coordinates are the classes themselves, and $K_n$ with its shift $D$ is this lattice with $w^{-1}$.** The line is the exceptional classes $e_n,\dots,e_3$, each handed to the next a lap. The three words are $e_1$, $e_2$ and the line class $\ell$. The list entry $a_{n-2}$ is the word $u=x\cdot e_1$, so $a_i=x\cdot w^{\,i-n+2}e_1$, and the laps of $e_1$ have the products $s_{|i-j|}$ of the inverse form. Backward the same mirror runs with its port reversed. No surface is offered for that.

**Why does the stretch pile up at plastic?** A line of $k=n-2$ words multiplies a growing mode by $\lambda_n^k$, so the junction must answer with that same factor, $F^*(\lambda_n)/F(\lambda_n)$. Its only pole outside the circle is plastic. As $\lambda_n\to\rho$ from below, the simple pole gives $(\rho-\lambda_n)\lambda_n^k\to-F^*(\rho)/F'(\rho)=\rho^4/(3\rho^2-1)$. For any fixed $1<r<\rho$, eventually $\lambda_n>r$, so the gap is $O(r^{-k})$. Hence $k\log(\rho/\lambda_n)\to0$: replacing $\lambda_n^k$ by $\rho^k$ leaves the limit unchanged. Each new point closes the gap by a factor tending to $\rho$, with the scaled gap tending to about $0.7221$. Backward the answer is inverted, $F/F^*$, and its poles outside the circle are the pair of size $\sqrt\rho$, where the [backward stretch](#what-does-a-negative-arm-length-give) piles up as a spiral.

**How do the dimensions stack on the surface?** Each blown-up point adds one class, one word of line and one dimension of hyperbolic space. The null directions at the two ends of the [axis](#which-form-does-a-rung-keep-and-where-is-its-time) are modes: along $e_n,\dots,e_3$ one grows by $\lambda_n$ per class and the other decays by the same factor. For either mode, the sum of the squared coefficients on the line is less than $\lambda_n^2/(\lambda_n^2-1)$ times the largest square. This bound tends to $\rho^3$, since $\rho^2-1=1/\rho$. McMullen realises the lap for $n\ge10$ as a map of the blown-up plane with entropy $\ln\lambda_n$. He places the blown-up points on a cuspidal cubic, at $p_i=(x_i,x_i^3)$ with $x_i=v_i+v_0/3$ for the eigenvector $v$ of eigenvalue $1/\lambda_n$, and as $n\to\infty$ his maps' two parameters tend to $(1/\rho,0)$, which he reads as a blow-up with infinitely many points ([2007, Theorem 1.1 and §11](https://doi.org/10.1007/s10240-007-0004-x)). His lap runs the cycle the other way. That is ours inverted and conjugated by the Cremona mirror, so his $v_i$ rise by $\lambda_n$ per class on $e_4,\dots,e_n$. Thus the offsets $x_i-v_0/3$ of $p_4,\dots,p_n$ form a geometric progression toward the cusp at infinity. It is the cubic's parameter, not distance along the curve, that records the stretch.

**Proved, checked and cited.** Proved by the substitutions above. The replay checks the table in exact integers for forward rungs 3 to 40 and backward rungs 1 to 40, the port reversal both ways, and each junction's own form and order. For $3\le n\le40$ it also checks that the mirrors' product moves a vector's products with the classes as the line and junction do. Measured in floating point: the scaled gap decreases over $10\le n\le60$ and is within $10^{-5}$ of its limit at 60; on rungs 10, 16 and 24 the eigenvector for $1/\lambda_n$ has the stated geometric coefficients in each cycle ordering. A set of delay lines closed through a mixing matrix is a feedback delay network ([Schlecht, 2020](https://arxiv.org/abs/2007.07337)), and $F^*/F$ is the ratio of Blaschke products [cited above](#where-do-the-stretch-and-the-spiral-of-plastic-go-on-a-rung). The surface maps, the points on the cubic, the limit parameters and that $\lambda_n\to\rho$ are McMullen's; the geometric spacing of his points is inferred here from his formula. Added here: the two integer junctions, that the rung number is the line's length alone, that running backward is the port reversed, the forward junction as the Cremona mirror with one step of the cycle, and plastic as the junction's pole with the gap's rate. Replay `cargo test --locked --offline --features experimental --test turn_comb`.

### Does the same delay preserve a growth limit?

**No.** Keep the forward junction above and cap its positive real multipliers
at $3/2$. An eight-word line passes. A lossless reflection with the same
measured delay admits a step that doubles the state. If the return changes,
check its law directly; with only a delay or an old law, withhold the verdict.

Let $g=b^+$ leave the junction and $w=b$ return. On a mode with multiplier
$x$, write $L(x)=w/g$. The junction gives $g/w=F^*/F$, so the loop closes at
$F=L F^*$, where $F=x^3-x-1$ and $F^*=1-x^2-x^3$.

* **Line.** With $L=x^{-8}$ the full lap polynomial is
  $P=x^8 F-F^*$. Since $P(1)=0$ and $P'(1)=-1$, it is negative just
  above one. For $x\ge3/2$, $F$ is positive and increasing and $F^*<0$.
  Thus some positive root lies strictly between one and the cap, none at or above it.
* **Reflection.** Reflect nine amplitudes about their mean: each becomes
  twice the mean minus its old value. This orthogonal map returns the first
  output immediately and stores the other eight for the next tick. With
  common side amplitude $z$, the mode equations are
  $9w=-7g+16z$ and $9xz=2g+7z$, giving $L=(9-7x)/(9x-7)$.
  There is no ambiguity in the immediate feedback: substituting
  $g=-w+u-\sigma$ leaves a nonzero coefficient $2/9$ on $w$.
  For an exact check, reflect $(11,2,\ldots,2)$ to get $(-5,4,\ldots,4)$.
  The table sends $(w,u,v,\sigma)=(-5,-1,-4,-7)$ to $(11,-2,-8,-14)$:
  the outgoing word agrees and all stored amplitudes double.

**Where is the ninth tick?** Both returns satisfy $L(1)=1$ and $L'(1)=-8$.
With $x=e^{i\theta}$, the negative phase slope at zero is eight ticks.
Read both one tick later at the same mark and the transfer is $x^{-1}L$,
giving nine. That reference tick is **not** another delay inside the loop.
Even the quadratic term agrees: $L(x)L(1/x)=1$ forces $L''(1)=72$ here.
For input $g_t=t^2$, the side state $z_t=t^2-9t+36$ gives
$w_t=(t-8)^2$, exactly the line's answer with matching initial contents.

**Can two readings distinguish the returns without knowing their initial
contents?** Open the loop and drive the return with a known input $g_t$.
For the reflection let $S_t$ be the sum of the eight stored side amplitudes
before the step; they need not agree. The full reflection gives
$9w_t=2S_t-7g_t$ and $9S_{t+1}=16g_t+7S_t$. Eliminating the sum gives
the two-reading residual
$$R_t=9w_{t+1}-7w_t+7g_{t+1}-9g_t=0.$$
After eight ticks the line gives $w_t=g_{t-8}$, so with $j=t-8$ the same
residual is $9g_{j+1}-7g_j+7g_{j+9}-9g_{j+8}$. The weights at offsets
$0,1,8,9$ kill the first three powers: $-7+9-9+7=0$,
$9-72+63=0$, and $9-576+567=0$. Their cubic moment is
$9-4608+5103=504$. Thus a quadratic can still match, but cubic input
$g_t=t^3$ gives residual $504$ for the flushed line and $0$ for every
initial reflection state. At tick eight the line returns zero, and a
reflection storing $224$ on each side returns zero too. At tick nine
they return $1$ and $-55$, respectively.

The classification requires an exact aligned input and output, a flushed
line, and these two fixed candidates. Before the flush, even the line can
give zero residual: its last initial word can make $(w_7,w_8)=(71,0)$,
also a reflection reading. A residual of zero does not identify an
unmodelled return; a result outside the two predicted values rejects the
model. With a trusted zero reset, a single nonzero impulse already
distinguishes an immediate reflection from the line, without waiting
eight ticks. Neither probe authorizes reusing the cap if the law then changes.

This checks positive real modes of fixed linear loops, not transient growth
or a time-varying network. The [integer replay](../../../tests/turn_comb/return_law.rs)
uses all nine ports and the junction matrix, checks the line's signs and
compares the two-reading residual to a direct FIFO:
`cargo test --locked --offline --features experimental --test turn_comb equal_delay`.

## Where can a second center attach?

Take the actual tree $E_n=T(1,2,c)$, $c=n-4$, not the polynomial continuation to negative arms. At a chosen vertex $v$ add **one edge to a new center** carrying two paths of lengths $s,t$ (new vertices on each path). Attaching at the old hub makes its degree four; attaching at an interior arm vertex gives a third branching vertex there.

**Why the attachment cannot stay finite.** Any tree with a vertex of degree at least four contains the four-leaf star $\widetilde D_4$. For two trivalent vertices, take the path between them and two off-path neighbors at each end: this is an affine $\widetilde D$ tree. On either subtree put weight 1 on the four leaves and 2 on the spine (just the hub for $\widetilde D_4$). The neighbor sum is twice the weight everywhere, so the Perron eigenvalue is 2. Proper connected enlargement strictly increases the adjacency spectral radius. Thus among trees with that branching, equality holds **only** for the affine D trees themselves. None can contain $E_n$ for $n\ge6$: two arms at its hub have length at least two, whereas at a branch vertex of affine D at most one arm can continue beyond the first neighbor.

**What can remain stable?** Count adjacency eigenvalues $\mu>2$ only. Bipartiteness supplies $-\mu$ as well; together they give one reciprocal Coxeter pair by $\mu^2=x+2+1/x$. The same count is the negative index of $2I-A$. Interlacing says adding one vertex raises it by at most one. Delete the new center here and what remains is $E_n$ and two positive-definite paths, so even this whole attachment gives at most two expanding directions. With one and **no** eigenvalue at 2, the remaining form after removing the expanding/contracting plane is positive definite. A null mode at the threshold is not a stable rotation.

**Placement table.** For $6\le n\le20$ and $1\le s\le t\le4$, the hub, both shorter arms and every site of long-arm depth $d\le6$ keep exactly **one** expanding direction and no null direction. Depth starts at 1 next to the hub. For $d>6$ sort $d-6$ and $c+1-d$ into $u\le v'$. The entries below are the *smallest* $v'\ge u$ giving **two** expanding directions. An unavailable depth is not a site. Below the listed threshold there is one expanding direction; the equality test below distinguishes rotation from null drift.

| New arm lengths | $u=1$ | $u=2$ | $u\ge3$ |
|---|---:|---:|---:|
| $(1,1)$ | never | 3 | $u$ |
| $(1,2)$ | 6 | 2 | $u$ |
| $(1,3)$ | 4 | 2 | $u$ |
| $(1,4),(2,2)$ | 3 | 2 | $u$ |
| $(2,3),(2,4),(3,3)$ | 2 | 2 | $u$ |
| $(3,4),(4,4)$ | 1 | 2 | $u$ |

**Why the boundary is sharp.** Eliminating the two pendant paths leaves a positive pivot $1/(s+1)+1/(t+1)$ at the new center: a length-$j$ path contributes $j/(j+1)$ to subtract from its parent. Eliminating that center subtracts the reciprocal $w=(s+1)(t+1)/(s+t+2)$ from just the old attachment diagonal. Thus the remaining determinant is $\det C-w\det C_{\hat v}$, where $C=2I-A(E_n)$ and $\hat v$ means delete the attachment vertex. The same path elimination at the old hub gives $\det C=9-n$. For $n\le9$ the base has no negative direction, so the strict Perron bound already accounts for the only one (the subtraction from a positive definite base, or from an affine base with nonzero Perron coordinate, leaves no null mode).

For $n>9$ the base has one negative direction. The cofactor for the hub or either shorter arm is positive: deleting that vertex leaves finite paths or a finite D tree and paths. At depth $d$ on the long arm the cofactor is $(c+1-d)(6-d)$: deleting the site leaves a path of length $c-d$ and the shortened star $T(1,2,d-1)$. Thus the determinant stays negative up to depth 6. Beyond that depth put $l=d-6$, $r=c+1-d$, so $n-9=l+r$. The determinant becomes $wlr-(l+r)$. Since the rank-one subtraction preserves the first negative direction, there are **two** precisely for $w>1/l+1/r$, **one plus one null** at equality, and **one with no null** below. For example, attach at depth 7 of $E_{12}$: arms $(1,1)$ leave one, $(2,2)$ give the null boundary, and $(3,3)$ give two.

The one-expanding trees are already covered by [McKee and Smyth's classification of all Salem trees, §7, Theorem 16](https://arxiv.org/html/math/0503480v1#S7). Their terminology includes the *trivial* bipartite case $\mu_{\max}^2\in\mathbb Z$, so one expanding pair alone is not a proof of a Salem **number** of degree at least four. The two-expanding trees lie outside that class by definition.

Replay `cargo test --locked --offline --features experimental --example pump_entry second_centers`. Independently of the determinant formula, it eliminates the tree from its leaves in exact rational arithmetic for every site and arm pair. A zero leaf pivot and its parent form a block of determinant $-1$; removing that block adds one negative and one positive direction and leaves its other neighbors unchanged. An isolated zero instead counts as null.

## Which tree reaches supersilver?

**An unweighted tree climbs the lower Salem ladder of supersilver.** Let the broom $B(m,r)$ be a hub with $m+1$ arms of two nodes and a path of $r$ nodes grown from the inner node of one arm. Put $P_m=x^3+ax^2-1$, the reciprocal cubic at [drive](../pump.md#set-the-rest-do-not-mistake-it-for-a-trajectory) $a=-m$, and $P_m^*=x^3P_m(1/x)$. The Coxeter law of the broom satisfies
$$(x-1)\,C_{B(m,r)}=\Phi_2\Phi_3^{\,m-1}\,(x^{r+2}P_m-P_m^*).$$
At $m=2$ the right side is $\Phi_2\Phi_3D_{r+2}$ with $D_n=x^nP_2-P_2^*$, so the broom's law is the rung $D_{r+2}$ of [the lower Salem ladder](../../research/phase/salem/ladders.md#which-ladder-can-reach-supersilver) with its factor $x-1$ traded for a half turn and a third turn. From $D_3$ on, every rung's Salem number is the stretch of an unweighted tree. The tree has two branch nodes, the hub of the affine $T(2,2,2)$ and the inner node that carries the path, so the [three-arm ceiling](#can-three-arms-pass-2) of 2 does not bind it.

*Proof.* Growing the path obeys the leaf recursion $C_{r+1}=(x+1)C_r-xC_{r-1}$. Its two modes $1$ and $x^r$ also span the right side, so the cases $r=0,1$ prove each $m$. For a tree with $n$ nodes A'Campo's relation gives $C(x)=x^{n/2}\chi(\sqrt x+1/\sqrt x)$, where $\chi$ is the adjacency characteristic polynomial. Expanding $\chi$ at the hub gives $(\mu^2-1)^{m-1}$ times a bracket affine in $m$, and $\mu^2-1$ becomes $\Phi_3(x)/x$. The right side is likewise $\Phi_3^{m-1}$ times an expression affine in $m$, so the cases $m=1,2$ prove every $m$.

The ladder's climb argument needs only that $P_m$ has a single root outside the circle, that $P_m^*<0$ for $x\ge1$, and that $D'_n(1)=6-m(n+1)$ is negative. The first two hold for every $m\ge1$, so for each $m$ the stretches rise strictly to the root of $P_m$ once the third holds. At $m=1$ the broom is the star $T(1,3,r)$ and its ceiling is Narayana's $1.46557$. At $m=2$ the ceiling is supersilver. At $m=3$ it is $3.10380$, the reciprocal of the dial's rest $\sqrt[3]\phi-1/\sqrt[3]\phi$ at charge $-3$. Every cubic reading of the [dial run backward](../../proofs/pump/degree.md#dialdegreeg--read-the-charge-from-a-companion-step) is thus the ceiling of an unweighted tree. The quartic reading at charge $-1$, the second-smallest Pisot number, is [no tree's ceiling](#which-ceilings-lie-below-golden). Replay `cargo test --locked --offline --features experimental --example pump_entry brooms_climb` for the identity and the exact climb at $m\le6$ and $r\le20$. The climb check counts sign changes of $D_n(1+y)/y$, which by Descartes' rule gives each rung exactly one root above 1, and checks that $P_m^*(1+y)$ has no positive coefficient. With $D_{n+1}=xD_n+(x-1)P_m^*$ and $D_n=x^nP_m-P_m^*$, these signs place each root below the next and below the root of $P_m$ without computing any root. Near the top the stretch differs from the root of $P_m$ by less than binary64 can resolve, $5\times10^{-17}$ at $m=6$, $r=20$.

[What the broom's readings miss](broom.md) follows its long tip by adjacency and its open path by Coxeter laps.

## Which tree reaches every reading at charge minus two?

**A forked spine climbs to the dial's charge $-2$ reading in every degree.** For $n\ge2$ take the affine $\tilde D_{2n+2}$, a spine of $2n-1$ nodes with two leaves at each end, and grow a path of $r$ nodes from the middle of the spine. Put $P_n=x^n-2x^{n-1}-1$, the dial's law at charge $-2$ read backward, and $P_n^*=x^nP_n(1/x)$. Then
$$(x-1)\,C=\Phi_2^2\,(x^n+1)\,(x^{r+2}P_n-P_n^*).$$

*Proof.* Expanding the adjacency polynomial at one node and applying A'Campo's relation gives $C=(x+1)\prod_iC_i-x\sum_iC_i'\prod_{j\ne i}C_j$. Here $C_i$ is the law of the $i$th branch at that node and $C_i'$ the law of that branch without its root. At the middle node two branches are forked arms of $n+1$ nodes, finite diagrams of type D with law $(x+1)(x^n+1)$, and without its root each has law $(x+1)(x^{n-1}+1)$. The third is the path $A_r$, with $(x-1)A_r=x^{r+1}-1$ and root-deleted law $A_{r-1}$; for $r=0$ read $A_0=1$ and $A_{-1}=0$. Taking out $\Phi_2^2(x^n+1)$ leaves $(x^{n+1}-x^n-x+1)A_r-(x^{n+1}+x)A_{r-1}$. Multiplied by $x-1$ this is $x^{r+2}P_n+x^n+2x-1$, and $x^n+2x-1=-P_n^*$.

Every $P_n$ is Pisot, $P_n^*<0$ for $x\ge1$, and $x^{r+2}P_n-P_n^*$ has derivative $-2r$ at $1$, so the climb argument of [the lower Salem ladder](../../research/phase/salem/ladders.md#which-ladder-can-reach-supersilver) gives a strict climb from $r=1$ to the root of $P_n$. The ceilings are $1+\sqrt2$ at $n=2$, supersilver at $n=3$, then $2.10692$, $2.05597$, $2.02907$. They fall to $2$, the [three-arm ceiling](#can-three-arms-pass-2), as $n$ grows.

At $n=3$ the forked spine and the broom $B(2,r)$ share the polynomial $x^{r+2}P_3-P_3^*$ for every $r$. At $r=0$ it is $(x-1)^3(x^2+x+1)$: both trees are affine and neither has a Salem factor. For $r\ge1$ they share the expanding Salem factor. The trees have $9+r$ and $7+r$ nodes, and their Cartan determinants are $-16r$ and $-12r$. Replay `cargo test --locked --offline --features experimental --example pump_entry forked_spines` for the exact identity and determinant at $2\le n\le7$, $0\le r\le16$, and the exact climb, by the same sign count as the broom's, at $2\le n\le7$, $1\le r\le16$.

## Which tree reaches every metallic mean?

**A double broom climbs to the dial's degree-two reading at every positive charge.** For $m\ge1$ let the double broom $DB(m,r)$ be a hub carrying a path of $r$ nodes and two more neighbours, each with $m$ leaves. Put $Q_m=x^2-mx-1$, whose root above one is the metallic mean $(m+\sqrt{m^2+4})/2$, the [dial's degree-two reading](../../proofs/pump/degree.md#dialdegreem--recover-a-charge-from-a-rest) at charge $m$, and $Q_m^*=x^2Q_m(1/x)$. Then
$$(x-1)\,C=\Phi_2^{2m-2}\,\bigl(x^2-(m-2)x+1\bigr)\,(x^{r+2}Q_m-Q_m^*),$$
and the Cartan determinant is $4^{m-1}(4-m)\bigl(4-m(r+2)\bigr)$.

*Proof.* The broom's leaf recursion reduces each $m$ to $r=0,1$. Expanding the adjacency polynomial at a node with $m$ leaves gives $\mu^{m-1}$ times an expression affine in $m$. With two such nodes the law is $\Phi_2^{2m-2}$ times a quadratic in $m$, since $\mu$ becomes $\Phi_2/\sqrt x$. The right side has the same form, so $m=1,2,3$ prove every $m$.

$Q_m$ is Pisot, $Q_m^*=1-mx-x^2<0$ for $x\ge1$, and $x^{r+2}Q_m-Q_m^*$ has derivative $4-m(r+2)$ at $1$. The climb argument of [the lower Salem ladder](../../research/phase/salem/ladders.md#which-ladder-can-reach-supersilver) therefore gives a strict climb to the metallic mean once $m(r+2)>4$. For $m\ge5$ the side factor also has a root above one, but that root is below $m-2$, and the stretch already exceeds $m-1$ at $r=0$. The ceilings are golden at $m=1$, where the double broom is the star $T(2,2,r)$, and silver $1+\sqrt2$ at $m=2$, where it is the forked spine of the previous section at $n=2$. They are bronze $3.30278$ at $m=3$ and $2+\sqrt5=\phi^3$ at $m=4$.

**The side factor walks the crystallographic turns.** $x^2-(m-2)x+1$ is the law of a unimodular integer $2\times2$ matrix of trace $m-2$. At $m=1,2,3$ it is the third, quarter and sixth turn $\Phi_3$, $\Phi_4$, $\Phi_6$. At $m=4$ it is the shear $(x-1)^2$ and the determinant vanishes for every $r$. Each leaf-carrying neighbour with its four leaves is an affine $\tilde D_4$, and the difference of the two null vectors also pairs to zero with the hub. From $m=5$ the factor grows, starting with $x^2-3x+1$, whose root is golden squared. So the side factor runs through the [rotate, lock and grow](star.md#readout-card-rotate-lock-or-grow) regimes in turn while the path climbs. Replay `cargo test --locked --offline --features experimental --example pump_entry double_brooms` for the exact identity and determinant at $1\le m\le8$, $0\le r\le16$, and the exact climb, by the broom's sign count, wherever $m(r+2)>4$.

### Which rhythm does a metallic mean encode?

There are two different trees here. The double broom has a Coxeter stretch. The **Stern–Brocot tree** gives that stretch, regarded as a real number, a left–right address. On $[0,1]$, Minkowski's question-mark function sends the mediant of Farey neighbours to the **midpoint of their images**, fixing 0 and 1. Thus rational nodes map to dyadic rationals with the same path. These are the finite-birthday surreal numbers in this interval. Use the integer-translate extension $?(j+t)=j+?(t)$ for integer $j$ and $0\le t\le1$. [Boca and Linden, §1](https://arxiv.org/html/1705.01238v4#S1) give the mediant identity and Denjoy's series for regular continued fractions:
$$?([0;a_1,a_2,\ldots])=2\sum_{k\ge1}(-1)^{k+1}2^{-(a_1+\cdots+a_k)}.$$

For a proper reduced fraction the finite sum has reduced denominator $2^{a_1+\cdots+a_k-1}$: only its last term has that denominator. Its image therefore has birthday $a_1+\cdots+a_k$. The endpoints 0 and 1 have birthdays 0 and 1. In an open subinterval the first Stern–Brocot node inside has the least denominator (every descendant has larger denominator); its image is the earliest-born dyadic **between the mapped endpoints**. The labels need not agree on the original interval. The correspondence preserves order and ancestry, not arithmetic: $?(1/3)=1/4$, $?(2/3)=3/4$, and $?(1/6)=1/32\ne ?(1/3)?(1/2)$.

The metallic mean $\beta_m=m+1/\beta_m$ has every continued-fraction digit equal to $m$. Its path repeats $R^mL^m$ from the positive tree's root 1. Denjoy's series for its fractional part is geometric, giving
$$?(\beta_m)=m+\frac{2}{2^m+1}.$$
Golden maps to $5/3$ and silver to $12/5$. The fractional binary block is $0^{m-1}1^m0$: as an integer it is $2(2^m-1)$ over the repeating-block denominator $2^{2m}-1$. Its least period is $2m$ (on the circle there is one run of $m$ ones and one of $m$ zeros). This non-dyadic rational is born on surreal day $\omega$, not on day $2m$. The period describes the **address of the slope**, not successive beats of a clock at that slope. For example, a golden-slope rotation has irrational slope even though its mapped address repeats.

**Only degree two repeats.** Lagrange showed that a real quadratic irrational has an eventually periodic continued fraction, and Euler that every eventually periodic one is a quadratic irrational (Hardy and Wright, *An Introduction to the Theory of Numbers*, §10.12). So among irrationals the question mark sends exactly the quadratic ones to non-dyadic rationals, the bijection Boca and Linden state. Plastic and the other cubic readings above have degree three, and Salem numbers have degree at least four. Their continued fractions never repeat, so their images are irrational and their binary and surreal sign expansions never repeat. A reading becomes a repeating rhythm exactly when it is a quadratic irrational: every metallic mean, and golden again at the cubic station where $x^3-2x-1=(x+1)(x^2-x-1)$. Whether the partial quotients of any cubic irrational follow a pattern, or even stay bounded, remains unknown.

Replay `cargo test --locked --offline --example turn_gaps question_mark` for the three functional equations, path correspondence, birthdays, simplest interior labels, and the first six metallic rhythms.

## Which rule finds any grown path's ceiling?

**Grow a path at any node; the ceiling is where the branch values sum to $x$.** Let $T$ be a tree on $n$ nodes, $v$ a node, and $C_r$ the law after growing a path of $r$ nodes at $v$. Put $E_v=C_T-C_{T-v}$ and $E_v^*=x^nE_v(1/x)$. Then
$$(x-1)\,C_r=x^{r+1}E_v-E_v^*,$$
so every such ladder is Salem's lower construction on $E_v$, and the families above are cases of it. Removing $v$ leaves branches $B_i$ rooted at the neighbours of $v$. Give a branch rooted at $b$ the value $u_B=x\,C_{B-b}/C_B$. Then
$$E_v=\prod_iC_{B_i}\,\Bigl(x-\sum_iu_{B_i}\Bigr).$$
The values compose from the leaves up. A leaf has $u=x/(x+1)$, and a root whose children have values $u_j$ has $u=x/(x+1-\sum_ju_j)$. When every branch is a finite diagram, the branch laws have their roots on the unit circle, so the ceiling is the largest solution of $\sum_iu_{B_i}=x$.

*Proof.* The leaf recursion has modes $1$ and $x^r$, so $r=0,1$ suffice. Tree laws are palindromic, so $E_v^*=C_T-xC_{T-v}$ and the right side at $r=0$ is $(x-1)C_T$. At $r=1$ the vertex formula at the new leaf gives $C_1=(x+1)C_T-xC_{T-v}$, and the right side is $(x-1)C_1$. The branch form is the vertex formula at $v$, with $C_{T-v}=\prod_iC_{B_i}$.

**One path step is a Möbius map that fixes $1$ and $x$.** Adding a node above a branch sends its value $s$ to $x/(x+1-s)$. That map fixes $1$ and $x$, with multipliers $1/x$ and $x$. In the coordinate $w=(s-1)/(s-x)$ the step is multiplication by $1/x$. A leaf has $w=x^{-2}$, so a path of $k$ nodes rooted at one end has $w=x^{-k-1}$ and value below $1$. A type-D arm of $k$ nodes rooted at the end away from its fork has $w=-x^{1-k}$ and value above $1$. A hub with $j$ leaves has $u=x(x+1)/(x^2-(j-2)x+1)$. Each family is now one line:
- Double broom: two hubs of $m$ leaves give $2x(x+1)=x\bigl(x^2-(m-2)x+1\bigr)$, which is $Q_m=0$.
- Forked spine: two type-D arms of $n+1$ nodes each have $u=(x^n+x)/(x^n+1)$, and $2u=x$ is $P_n=0$.
- Broom: the leaf at the path node has $u=x/(x+1)$. The hub's two-node arms have $u_2=x(x+1)/\Phi_3$ and the hub has $x/(x+1-mu_2)$. The sum equals $x$ exactly when $(x-1)\Phi_3=mx^2$, which is $P_m=0$.

### What does a wider cut have to remember?

The tree's simplification is **one boundary amplitude per branch**, not exclusive ownership of a one-variable polynomial. Any finite graph has a characteristic polynomial in one spectral variable. To see what the tree gains, use the adjacency pencil $zI-A$: $z$ is a spectral parameter, an adjacency eigenvalue only when the pencil is singular, **not** the Coxeter multiplier $x$ above. Choose any vertex as root. Removing the parent edge cuts off a whole branch. From the leaves inward its scalar pivot is
$$s_v=z-A_{vv}-\sum_{w\text{ child of }v} A_{vw}^2/s_w.$$
Indeed, eliminating a child changes only its parent's diagonal, since there is no other edge out of that branch. A leaf starts with $z-A_{vv}$. Equivalently $s_v$ is the branch determinant divided by the determinant with its root removed. Their product over all pivots gives the full determinant; the last scalar is the root balance. These are rational identities: clear denominators before evaluating at a pole, or one can miss modes vanishing at the root.

**Eliminate the hub first instead.** If its diagonal pivot is $d\ne0$ and the three incident entries are $-w_i$, the matrix on its neighbours becomes $K-ww^{\mathsf T}/d$. This subtracts $w_i^2/d$ on each diagonal and adds an edge of weight $w_iw_j/d$ between each pair. In a tree the three edges are new; on a graph with loops this contribution adds to any existing edge. For a conductance Laplacian $d=\sum w_i$ this is the classical **star–triangle** rule. It preserves the boundary response, not vertex count or the spectrum of the reduced matrix by itself. See [Dörfler and Bullo on Kron reduction](https://doi.org/10.1109/TCSI.2012.2215780).

A strip of width $k$ generally needs a $k$-component boundary amplitude and a matrix rather than a scalar pivot. Closing a period into a ring connects its adjacency spectrum to the growth of modes along the strip. See [periodic strips: transfer matrices and growth](strips.md) for the determinant identity, the Salem examples, and how to measure growth separately from propagation direction.

**Witnesses beyond the three families.** The dial readings $x^n-mx^{n-1}-1$ with $4\le n\le7$ and $3\le m\le6$ were screened in floating point over every choice of two or three branches of at most nine nodes. Each hit was then confirmed exactly. Five readings have witnesses, all grown at a node with two branches:

| Reading | Degree, charge | Nodes | Companion | Its root |
|---|---|---|---|---|
| $3.03574$ | $4,-3$ | 13 | $x^4-x^3-x^2-x+1$ | $1.72208$ |
| $4.01545$ | $4,-4$ | 15 | $x^4-2x^3-2x^2-2x+1$ | $2.89005$ |
| $3.01215$ | $5,-3$ | 15 | $x^4-2x^3+x^2-2x+1$ | $1.88320$ |
| $3.00409$ | $6,-3$ | 18 | $x^6-x^5-x^4-x^3-x^2-x+1$ | $1.94686$ |
| $3.00137$ | $7,-3$ | 19 | $x^6-2x^5+x^4-2x^3+x^2-2x+1$ | $1.97482$ |

In each, $E_v$ is $x$ times half and third turns times the dial law times the companion. Every companion is a Salem law: with $y=x+1/x$ it has one root above $2$ and the rest between $-2$ and $2$. Each companion's root lies below the charge, so the reading is the ceiling.

**Each companion is a rung of the star ladder one charge down.** The companion at degree $n$ and charge $-m$ is the Salem factor of the star with $m$ one-node arms and one arm of $n-2$ nodes: that star's law is a power of $x+1$ times the companion. Lengthening the long arm grows a path at the hub, whose branches are $m$ leaves, so the rule gives $E_v=x(x+1)^{m-1}(x-m+1)$ and, for an arm of $k$ nodes,
$$(x-1)\,C_k=(x+1)^{m-1}\bigl(x^{k+2}(x-m+1)+(m-1)x-1\bigr).$$
Its stretches climb to the integer $m-1$, so each witness is its dial law times one rung of the star ladder a charge below. At $m=3$ the star is $\tilde D_4$ with one arm lengthened.

**The companion survives because both branches carry it.** Multiplied out, the branch form reads
$$E_v=x\prod_iC_{B_i}-x\sum_iC_{B_i-b_i}\prod_{j\ne i}C_{B_j},$$
so with $k\ge2$ branches a factor of every branch law divides $E_v$, and so does its $(k-1)$st power. One branch is not enough: a single leaf has law $x+1$ but $E_v=x^2$. In every witness both branch laws contain the companion. In the charge $-4$ witness both branches are the star itself, rooted at the inner node of its long arm. In the quartic charge $-3$ witness they are the star rooted at the tip of its long arm and at the arm's inner node. A search for a reading can therefore start from branches that share a Salem factor and ask whether the cofactor is the dial law.

The screen found no witness for charge $-4$ in degrees five to seven, or for charges $-5$ and $-6$. Shearer's theorem still makes each of those readings a limit of tree stretches. Replay `cargo test --locked --offline --features experimental --example pump_entry grown_paths` for the identity at every node of $E_8$ and of an eight-node tree through $r=6$. The same test checks each witness's factorization, and that every companion stays positive from its charge up, is its star's Salem factor and divides both branch laws.

**Exactly four stars stretch by the smallest quartic Salem number.** The first companion, $1.72208$, is the smallest Salem number of degree four. A quartic Salem law reads $y^2+ay+b$ with one root above $2$ and one inside $(-2,2)$. A root below $(1+\sqrt{13})/2$ would force $-4\le a\le0$, and none of those five values leaves an integer $b$. Its law divides the laws of the four-armed star $1,1,1,2$ and of the three-arm stars $T(3,3,3)$, $T(2,4,4)$ and $T(2,3,7)$, and of no other star. A star's law has at most one root above $1$: deleting the hub leaves paths, so by interlacing only the top adjacency eigenvalue can pass $2$. So the factor fixes the stretch, and adding a node strictly raises it. $T(1,b,c)$ and $T(2,2,c)$ stay below golden. With $a\ge3$ every other three-arm star contains $T(3,3,3)$, with $a=2$ and $b\ge4$ every other contains $T(2,4,4)$, and $T(2,3,c)$ passes $1.72208$ once, at $c=7$. A four-armed star other than $\tilde D_4$ contains the star $1,1,1,2$, and five arms already stretch by $(3+\sqrt5)/2$. In [McMullen's](https://doi.org/10.1007/s102400200001) notation, which counts the hub in each arm, the three are $Y_{4,4,4}$, $Y_{3,5,5}$ and $Y_{3,4,8}$. His §7 identifies the smallest Salem numbers of degrees 6, 8 and 10 as the stretches of $Y_{3,3,4}$, $Y_{2,4,5}$ and $Y_{2,3,7}$, so every smallest Salem number of degree at most ten is a three-arm star stretch. Replay `cargo test --locked --offline --features experimental --example pump_entry four_stars` for the four divisions, the sweep that finds no other three-arm star through $a+b+c=24$, and the smallest quartic.

**The run ends at degree twelve.** Above $1$ and below plastic, the only tree stretches are those of $Y_{2,4,5}$ and of $Y_{2,3,r}=E_{r+3}$ for $r\ge7$ ([McMullen, Theorem 7.6](https://people.math.harvard.edu/~ctm/papers/home/text/papers/cox/cox.pdf)), and $Y_{2,4,5}$ shares $E_{13}$'s Salem number. So the stretch alone does not identify the tree: with $H=x^8-x^5-x^4-x^3+1$, $Y_{2,4,5}=T(1,3,4)$ has law $(x+1)H$ and $E_{13}=T(1,2,9)$ has law $(x+1)(x^4+1)H$, but their absolute Cartan determinants, $2$ and $4$, tell the lattices apart (`cargo test --locked --offline --features experimental --lib three_affine_floors_and_one_shared_stretch`). The $E_n$ stretches rise with $n$, and $E_{15}$'s already passes $1.3$. So below $1.3$ a tree can stretch only by the Salem numbers of $E_{10}$ to $E_{14}$: $1.17628$, $1.23039$, $1.26123$, $1.28064$ and $1.29349$, of degrees $10,10,10,8,10$. [Boyd's table of Salem numbers below 1.3](http://www.cecm.sfu.ca/organics/papers/boyd/paper/html/Salem.html) has entries of every even degree from $12$ to $30$ and of degrees $34$, $36$ and $44$. The smallest Salem number of each of those degrees therefore lies below $1.3$, with a degree that no tree stretch below $1.3$ has, so no tree reaches it. Replay `cargo test --locked --offline --features experimental --example pump_entry small_tree_stretches` for the exact signs at $13/10$ through $E_{20}$ and the five degrees.

## What does an affine floor factor into?

**The sphere and its cone points.** Write $[p]=(x^p-1)/(x-1)$, the law of a path of $p-1$ nodes. Each affine tree extends a finite star whose arms have $p$, $q$ and $r$ nodes counting the shared hub. Its law is $(x-1)^2$ times the finite star's arm laws:
$$\tilde E_6=(x-1)^2[2][3][3],\quad\tilde E_7=(x-1)^2[2][3][4],\quad E_9=\tilde E_8=(x-1)^2[2][3][5],\quad\tilde D_n=(x-1)^2[2][2][n-2].$$
The factor $(x-1)^2$ is the law of the Kronecker pair, two nodes joined by a double edge, with Cartan matrix $\begin{pmatrix}2&-2\\-2&2\end{pmatrix}$. [Beilinson](https://doi.org/10.1007/BF01681436) showed that the tilting bundle $\mathcal O\oplus\mathcal O(1)$ makes the bounded derived category of coherent sheaves on the projective line equivalent to the bounded derived category of representations of the two-arrow Kronecker quiver. The equivalence is derived only: the two abelian categories are different. Over $\mathbb C$ that line is the Riemann sphere, the plane plus one point at infinity.

The triples are the rotation orders of the polyhedral groups whose binary covers [Lenzing and de la Peña](https://arxiv.org/abs/math/0611532) attach to the extended Dynkin types. For the icosahedron the axes pass through edge midpoints, face centers and vertices, with stabilizer orders $2,3,5$. Their images are the three cone points of the **quotient orbifold**, not singularities of the ordinary projective line. At unity the factors $\Phi_2\Phi_3\Phi_5=[2][3][5]$ record those orders alongside the Kronecker factor $(x-1)^2$. The long arm contributes the golden fifth turn, with $2\cos(2\pi/5)=1/\phi$. Rank ten compactifies flat $E_8$ space instead, adding the null root as its [single cusp](star.md#where-is-the-first-hyperbolic-cusp).

*Proof for $\tilde D_n$, $n\ge5$.* Expand at one branch node with the vertex formula above. Its branches are two leaves and a finite type-D diagram of $n-2$ nodes, with law $(x+1)(x^{n-3}+1)$ and root-deleted law $(x+1)(x^{n-4}+1)$. That gives $(x+1)^2[(x^2+1)(x^{n-3}+1)-(x+1)(x^{n-3}+x)]=(x+1)^2(x-1)(x^{n-2}-1)$. The three exceptional floors and $\tilde D_4$ are finite checks. Replay `cargo test --locked --offline --features experimental --example pump_entry affine_floors` for the Kronecker law, the three exceptional floors and $\tilde D_n$ through $n=16$.

## Which modules does the tick move?

**The source-first tick acts as inverse Auslander–Reiten translation on dimension vectors.** Orient a tree so every arrow runs from one bipartite class to the other, and consider finite-dimensional representations of its hereditary path algebra over an algebraically closed field. At a source $i$, the indecomposable projective $P_i$ has one-dimensional spaces at $i$ and its neighbours, with identity maps on the outgoing arrows; it is not a direct sum of simples. At a sink $P_i$ is simple. Reflect first at every source and then at every original sink. This Coxeter element sends $\dim M$ to $\dim\tau^{-1}M$ for every indecomposable non-injective $M$ ([Bernstein, Gelfand and Ponomarev](https://doi.org/10.1070/RM1973v028n02ABEH001526); [Assem, Simson and Skowroński](https://doi.org/10.1017/CBO9780511614309)). Reversing the sweep reverses the translation. Other reflection orders on the tree are conjugate, not necessarily the same matrix in the marked coordinates. Starting at the projectives and stopping at injectives gives the preprojective dimension vectors. The three regimes of the [readout card](star.md#readout-card-rotate-lock-or-grow) are representation types:

- **Rotate is finite type** ([Gabriel](https://doi.org/10.1007/BF01298413)). On $E_6$, $E_7$ and $E_8$ the orbits run through exactly $36$, $63$ and $120$ dimension vectors, the positive roots, and then leave the positive cone. Every indecomposable module is preprojective.
- **Lock is tame type** ([Dlab and Ringel](https://doi.org/10.1090/memo/0173)). On $\tilde E_8$ every orbit stays positive, and thirty steps add a positive multiple of the null root $\delta$. It is the same $\delta$ at which [rank nine's root directions close up](star.md#where-is-the-first-hyperbolic-cusp).
- **Grow is wild type.** For a connected diagram of neither finite nor affine type, [Ringel](https://doi.org/10.1007/BF01450490) proved that the spectral radius of the Coxeter transformation exceeds $1$ and is a simple eigenvalue strictly larger in modulus than every other. An orbit with a component on its eigenline therefore grows at exactly the stretch. On $E_{10}$ all ten preprojective orbits stay positive with form value $1$, and their heights grow by Lehmer's number per step.

On $E_{10}$, then, the stretch gives the asymptotic growth factor of preprojective dimension vectors. Replay `cargo test --locked --offline --features experimental --example pump_entry auslander_reiten` for the three regimes: the exact root counts, the thirty-step shift by $\delta$, and the Lehmer growth over 200 steps.

## Where does each rung sit on a weighted projective line?

**Three algebras share each weight type, and only the star is a rung.** [Geigle and Lenzing](https://doi.org/10.1007/BFb0078849) attach to weights $p,q,r$ the weighted projective line $\mathbb X(p,q,r)$, a projective line with cone points of those orders. They show that its coherent sheaves are derived equivalent to modules over [Ringel's](https://doi.org/10.1007/BFb0072870) canonical algebra $C(p,q,r)$. Its quiver runs from a source through arms of $p-1$, $q-1$ and $r-1$ vertices to a sink, and one relation leaves two independent paths from source to sink. [Lenzing and de la Peña](https://doi.org/10.1007/s00209-010-0663-z) note that deleting the source leaves the path algebra of the star $[p,q,r]$, whose arms have $p$, $q$ and $r$ nodes counting the hub, so $C$ is a one-point extension of that star. Their extended canonical algebra $\hat C$ is a one-point extension of $C$ by an indecomposable projective, and every choice gives the same derived category. At weights $2,3,r$ the star, $C$ and $\hat C$ have $r+3$, $r+4$ and $r+5$ vertices. Only the star is a rung: $[2,3,r]=E_{r+3}$.

**The sign of $\chi$ places the rungs.** The orbifold Euler characteristic $\chi=1/p+1/q+1/r-1$ is $1/r-1/6$ at weights $2,3,r$. Coherent sheaves on $\mathbb X$ and modules over $C$ are tame domestic, tame tubular or wild as $\chi$ is positive, zero or negative, by Geigle and Lenzing as [Barot, Kussin and Lenzing](https://arxiv.org/abs/1208.3761) state it in §2. Lenzing and de la Peña tie this to the star: $C$ is domestic when $[p,q,r]$ is Dynkin and tubular when it is extended Dynkin. So $E_5$ through $E_8$ ($r\le5$) lie on the domestic side, $E_9=\tilde E_8$ ($r=6$) is the tubular point, and $E_{10}$ onward ($r\ge7$) is wild: the same three regimes as the [tick's modules](#which-modules-does-the-tick-move).

**The same sign names a three-dimensional geometry. Cited.** For weights $p,q,r\ge2$, intersect the surface $z_1^p+z_2^q+z_3^r=0$ with the unit sphere of $\mathbb C^3$. [Milnor (1975, §1)](https://webhomes.maths.ed.ac.uk/~v1ranick/papers/milnbries.pdf) shows that the resulting 3-manifold $M(p,q,r)$ is a coset space $\Pi\backslash G$ of a simply connected three-dimensional Lie group by a discrete subgroup. Here $G$ is the unit quaternions $SU(2)$, a nilpotent group, or the universal cover of $SL(2,\mathbb R)$ as $\chi$ is positive, zero or negative. In the positive case $\Pi$ is finite of order $4/(pqr\chi^2)$. At $(2,3,5)$, $\chi=1/30$ and $pqr=30$, so the order is $4\cdot900/30=120$: the 120 norm-one icosians, the vertices of the 600-cell, whose 14,400 products [the lattice page](lattice.md#glue-three-blocks-do-not-just-stack-them) checks. Milnor credits Brieskorn (1966) with the rule that $M$ has the homology of a 3-sphere exactly when $p,q,r$ are pairwise coprime. So the weights $(2,3,5)$ give a spherical homology sphere. The tubular point $(2,3,6)$ gives a nil manifold that is not a homology sphere, since 6 shares a factor with 2 and with 3. The wild weights $(2,3,r)$, $r\ge7$, give manifolds modelled on the universal cover of $SL(2,\mathbb R)$; these are homology spheres exactly when $r$ is prime to 6, as at the Hurwitz type $(2,3,7)$.

**Three forms put a null direction beside $E_8$; keep them apart.**

- **A rank-one radical, proved and checked.** The affine star $[2,3,6]=\tilde E_8$ is positive semidefinite, and `Cartan::radical` returns exactly one vector, its null root ([the cusp chart](star.md#where-is-the-first-hyperbolic-cusp)). Replay `cargo test --locked --offline --features experimental --lib affine_e8_ends_on_one_wall`.
- **A rank-two radical, cited.** The Milnor lattice of a simple elliptic singularity is $E_6$, $E_7$ or $E_8$ plus a two-dimensional radical ([Ebeling, 1985, introduction](https://archive.mpim-bonn.mpg.de/id/eprint/1796/1/preprint_1985_13.pdf)). It is a different lattice from the affine star's form, which has only one null direction.
- **A hyperbolic pair, proved and checked.** $E_{10}=T_{2,3,7}$ is $E_8\oplus U$ of signature $(9,1)$. Its null vectors $\delta$ and $\delta+\alpha_8$ pair to $-1$, so they span a hyperbolic plane, not a radical ([rank ten](star.md#the-unity-rung-steps-the-first-salem-rung-trades-with-a-boost-plane)). Replay `cargo test --locked --offline --features experimental --example pump_entry rank_ten_has_one_ideal_vertex` and `lattice_ladder` for the null vector, the rank-ten Gram matrix and the 120 units.

**Lehmer's polynomial belongs to the star, not to the sheaves.** For an algebra whose Cartan matrix $C$ counts the paths between vertices, the Coxeter transformation is $\Phi=-C^{\mathsf T}C^{-1}$, the Coxeter matrix of the Euler form $\langle x,y\rangle=x^{\mathsf T}C^{-\mathsf T}y$. On a tree's path algebra its characteristic polynomial is the tree's law. At weights $2,3,r$ the star, the canonical algebra and the extended canonical algebra have
$$E_{r+3},\qquad (x-1)^2[2][3][r],\qquad (x+1)(x-1)^2[2][3][r]-xE_{r+3},$$
the last two from Lenzing and de la Peña. The canonical law has every root on the unit circle for every $r$, wild or not. At the [Hurwitz](https://doi.org/10.1007/BF01443420) type $(2,3,7)$, where $\chi=-1/42$, the star $[2,3,7]=E_{10}$ has Lehmer's polynomial, $C$ has $(x-1)^2\Phi_2\Phi_3\Phi_7$, and $\hat C$ has $\Phi_{42}$. Lenzing and de la Peña list $(2,3,7)$ among the weights whose $\hat C$ has spectral radius one, with period $42$. Lehmer's polynomial does reach an extended canonical algebra, at the domestic type $(2,3,5)$. There $(x-1)^2[2][3][5]=E_9$, so the formula reads $(x+1)E_9-xE_8$, which is $E_{10}$, and Lenzing and de la Peña show $\hat C(2,3,5)$ derived equivalent to the path algebra of $[2,3,7]$.

**The published $E_n$-chain is a fourth reading.** [Kussin, Lenzing and Meltzer](https://doi.org/10.1016/j.aim.2013.01.006) call the stable categories of vector bundles on $\mathbb X(2,3,r)$, vector bundles modulo line bundles, the $E_n$-chain. For $r\ge3$ they represent each by the Nakayama algebra $A_{2(r-1)}(3)$, an equioriented path of $2(r-1)$ vertices with every three-arrow path zero. The chain runs $A_2,D_4,E_6,E_8$ for $r=2,\dots,5$, is tubular at $r=6$ and wild beyond. It matches the star ladder only at $E_8$, though both turn tubular at $r=6$. At $(2,3,7)$ its Coxeter polynomial is again $\Phi_{42}$ (their Proposition 7.7, after Hille and Müller).

Replay `cargo test --locked --offline --features experimental --example pump_entry weighted_projective` for each Euler-form law: the star against its tree law and the two formulas for $r$ from $2$ to $12$, Lehmer's polynomial on $E_{10}$ and $\hat C(2,3,5)$, $\Phi_{42}$ on $\hat C(2,3,7)$ and $A_{12}(3)$, and the $D_4$, $E_6$ and $E_8$ laws on $A_4(3)$, $A_6(3)$ and $A_8(3)$.

## Which weight types return exactly to one?

**Spectral radius one is not yet a return.** [Lenzing and de la Peña](https://doi.org/10.1007/s00209-010-0663-z) list $38$ wild weight types whose extended canonical algebra $\hat C$ has every Coxeter root on the unit circle, each with a cyclotomic factorization and a period (Table 2 of the [arXiv version](https://arxiv.org/abs/math/0611532)). An integer matrix whose roots are roots of unity returns to the identity exactly when it is diagonalizable, and then its order is the least common multiple $h$ of its cyclotomic indices. A repeated factor can instead carry a Jordan block. Built from path counts, every listed algebra has the listed factors, and $\Phi^h$ decides the return:

- **$35$ types return at the listed period.** They include the fourteen triples that Lenzing and de la Peña match with Arnold's exceptional unimodal singularities (their Table 4), from $E_{12}$ at $(2,3,7)$, with law $\Phi_{42}$ and $h=42$, to $U_{12}$ at $(4,4,4)$, with law $\Phi_2^2\Phi_4^2\Phi_6\Phi_{12}$ and $h=12$.
- **Two types drift.** At $(3,3,3,3)$ and $(2,2,2,2,4)$, with laws $\Phi_2\Phi_3^3\Phi_6^2$ and $\Phi_2^4\Phi_3\Phi_6^2$, $N=\Phi^6-I$ is nonzero with $N^2=0$, so $\Phi^{6k}=I+kN$ never returns. The table lists their period as $\infty$.
- **One listed period is not the order.** At $(2,3,10)$ the law is $\Phi_2\Phi_{16}\Phi_{18}$, so $\Phi$ has order $144$. The table's $72$ fails: there the $\Phi_{16}$ eigenvalues reach $-1$.

In total, **36 of the 38 transformations return to the identity**: 35 at the reported order and one at the corrected order 144. The other two drift. In the census below, the middle column gives cyclotomic **indices**, with exponents for multiplicities: $2^2,22$ means $\Phi_2(x)^2\Phi_{22}(x)$.

| Weights of $\hat C$ | Cyclotomic indices | Exact order |
|---|---|---:|
| (2,3,7) | $42$ | 42 |
| (2,3,8) | $2,10,30$ | 30 |
| (2,3,9) | $3,12,24$ | 24 |
| (2,3,10) | $2,16,18$ | 144 |
| (2,4,5) | $2,6,30$ | 30 |
| (2,4,6) | $2^2,22$ | 22 |
| (2,4,7) | $2,9,18$ | 18 |
| (2,4,8) | $2^2,4,12,14$ | 84 |
| (2,5,5) | $5,20$ | 20 |
| (2,5,6) | $2,8,16$ | 16 |
| (2,5,7) | $11,12$ | 132 |
| (2,6,6) | $2^2,3,6,10,12$ | 60 |
| (3,3,4) | $3,24$ | 24 |
| (3,3,5) | $2,3,6,18$ | 18 |
| (3,3,6) | $3^2,15$ | 15 |
| (3,3,7) | $2,3,4,10,12$ | 60 |
| (3,4,4) | $2,4,16$ | 16 |
| (3,4,5) | $13$ | 13 |
| (3,4,6) | $2,3,9,10$ | 90 |
| (3,5,5) | $2,5,8,10$ | 40 |
| (4,4,4) | $2^2,4^2,6,12$ | 12 |
| (4,4,5) | $2,4,8,9$ | 72 |
| (2,2,2,3) | $2^2,18$ | 18 |
| (2,2,2,4) | $2^3,14$ | 14 |
| (2,2,2,5) | $2^2,3,6,12$ | 12 |
| (2,2,2,6) | $2^3,8,10$ | 40 |
| (2,2,3,3) | $2,3,4,12$ | 12 |
| (2,2,3,4) | $2^2,5,10$ | 10 |
| (2,2,3,5) | $2,7,8$ | 56 |
| (2,2,4,4) | $2^3,4,6,8$ | 24 |
| (2,3,3,3) | $3^2,9$ | 9 |
| (2,3,3,4) | $2,3,6,7$ | 42 |
| (3,3,3,3) | $2,3^3,6^2$ | $\infty$ |
| (2,2,2,2,2) | $2^4,10$ | 10 |
| (2,2,2,2,3) | $2^3,4,8$ | 8 |
| (2,2,2,2,4) | $2^4,3,6^2$ | $\infty$ |
| (2,2,2,3,3) | $2^2,3,5,6$ | 30 |
| (2,2,2,2,2,2) | $2^5,4,6$ | 12 |

**No return is a ladder rung.** None of the $38$ laws equals or divides the law of a returning backward rung $Q_m$, $m=1,2,3,5,8,13$, or of any forward rung $E_n$. One period of $n$ settles every $E_n$: at a primitive $k$th root of unity $\zeta$, $(\zeta-1)E_n(\zeta)=\zeta^{n-2}F(\zeta)+R(\zeta)$ depends only on $n$ mod $k$, so whether $\Phi_k$ divides $E_n$ repeats with period $k$. Only one squarefree part divides any $E_n$: $\Phi_2\Phi_{18}$ from $(2,2,2,3)$, which is $E_7$'s law and divides exactly the $E_n$ with $n\equiv7$ mod $18$. The full law $\Phi_2^2\Phi_{18}$ still divides none, since for odd $n$ the derivative of $x^{n-2}F+R$ at $-1$ is $1-n\neq0$.

Replay `cargo test --locked --offline --features experimental --example pump_entry weighted_projective_types` for all $38$ factorizations, the $35$ returns, the two drifts, the order $144$ at $(2,3,10)$, and the divisibility checks.
